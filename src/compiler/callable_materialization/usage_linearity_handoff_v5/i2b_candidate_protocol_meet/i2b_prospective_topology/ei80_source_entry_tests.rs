//! Genuine textual source admission and complete custody controls.
//! Default-budget refusals and finite-budget semantic coverage stay distinct.

#[path = "c3_ir1_source_tests.rs"]
mod c3_ir1;

use super::*;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::module::DefinitionKind;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceEntryRealizationV1;
use crate::structure_graph::StructureGraph;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug)]
enum Subject {
    Tail,
    NonTail,
    Mixed,
    ExternalResidual,
    InternalResidual,
}

impl Subject {
    fn label(self) -> &'static str {
        match self {
            Self::Tail => "tail_full",
            Self::NonTail => "non_tail_full",
            Self::Mixed => "mixed_full",
            Self::ExternalResidual => "external_let_residual",
            Self::InternalResidual => "internal_let_residual",
        }
    }

    fn expected(self, initial: i64) -> i64 {
        initial
            + match self {
                Self::Tail | Self::ExternalResidual => 2,
                Self::NonTail | Self::InternalResidual => 4,
                Self::Mixed => 3,
            }
    }

    fn source(self, initial: i64) -> String {
        let body = match self {
            Self::Tail | Self::ExternalResidual => "if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}",
            Self::NonTail => "if{eq{n, 0}, a, add{1, recur{add{a, 1}, sub{n, 1}}}}",
            Self::Mixed => {
                "if{eq{n, 0}, a, if{eq{n, 1}, recur{add{a, 1}, sub{n, 1}}, add{1, recur{add{a, 1}, sub{n, 1}}}}}"
            }
            Self::InternalResidual => {
                "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}"
            }
        };
        let main = match self {
            Self::ExternalResidual => format!("let{{q, recur{{{initial}}}, q{{2}}}}"),
            _ => format!("recur{{{initial}, 2}}"),
        };
        format!("fn{{main, {{}}, {main}}}\nfn{{recur, {{a, n}}, {body}}}\n")
    }

    fn direct_arities(self) -> &'static [usize] {
        match self {
            Self::Tail | Self::NonTail => &[2, 2],
            Self::Mixed => &[2, 2, 2],
            Self::ExternalResidual | Self::InternalResidual => &[1, 2],
        }
    }

    fn has_let(self) -> bool {
        matches!(self, Self::ExternalResidual | Self::InternalResidual)
    }
}

struct OwnedText(std::path::PathBuf);

impl Drop for OwnedText {
    fn drop(&mut self) {
        // The directory was created with create_dir, never adopted or reused.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn acquire(subject: Subject, initial: i64) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let acquisition = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei80_source_{}_{}",
        std::process::id(),
        acquisition
    ));
    std::fs::create_dir(&directory).expect("EI80 fixture must own a new directory");
    let _owned = OwnedText(directory.clone());
    let path = directory.join("program.loom");
    let text = subject.source(initial);
    std::fs::write(&path, text.as_bytes()).expect("EI80 source write");
    let check_bytes = || assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    check_bytes();
    println!(
        "EI80_SOURCE case={} initial={initial} acquisition={acquisition} stage=Source.link begin=1",
        subject.label()
    );
    // Exactly one linker acquisition and ordinary derivation for this run.
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
        .unwrap_or_else(|error| panic!("{}({initial}) Source.link: {error:#}", subject.label()));
    check_bytes();
    assert_source_context(parsed.module()).unwrap();
    let erased = EvidenceErasedMonoCatProgram::validate(parsed).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) Source.evidence-erasure: {error:?}",
            subject.label()
        )
    });
    let typed = semantic_signature::derive(erased).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) Source.semantic-derive: {error:#}",
            subject.label()
        )
    });
    assert_source_context(typed.module()).unwrap();
    assert!(typed.module().callable_topology.is_none());
    println!(
        "EI80_SOURCE case={} initial={initial} acquisition={acquisition} stage=Source.semantic-derive result=Typed acquisitions=1 expected_scalar={} execution=NOT_RUN",
        subject.label(),
        subject.expected(initial)
    );
    typed
}

fn assert_producer_tables(subject: Subject, module: &MonoCatModule) {
    // Names locate the one declaration in this owned fixture only. Every
    // relationship below uses exact graph/definition/binder coordinates; P
    // independently checks source authority before any admission.
    let declarations: Vec<_> = module
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == "recur").then_some(id))
        .collect();
    assert_eq!(
        declarations.len(),
        1,
        "fixture must contain one recur declaration"
    );
    let declared = declarations[0];
    let entry = module
        .source_entries
        .get(&declared)
        .expect("declared recursion must have an actual source-entry row");
    assert_eq!(entry.root, module.definitions[declared].root);
    assert_eq!(entry.realization, SourceEntryRealizationV1::CurriedStages);
    assert_eq!(entry.parameter_binders.len(), 2);
    assert_eq!(entry.stages.len(), 2);
    assert_eq!(entry.stages[0].construction, entry.root);
    assert_eq!(
        entry.stages[1].construction,
        module.definitions[entry.stages[0].helper].root
    );
    assert!(
        module.source_tail_transfers.is_empty(),
        "EI80 defers multiargument Iterate"
    );
    assert!(
        module.graph.nodes.iter().all(|(_, node)| !matches!(
            node,
            MonoCatNode::CatIterate { .. } | MonoCatNode::CatCurrentClosure
        )),
        "declared multiargument self-reference is neither a helper self-call nor a loop transfer"
    );

    let mut protocols = Vec::new();
    for (ordinal, stage) in entry.stages.iter().enumerate() {
        assert_eq!(
            stage.applied_parameters.as_ref(),
            &entry.parameter_binders[..ordinal]
        );
        let helper = &module.definitions[stage.helper];
        assert_eq!(helper.kind, DefinitionKind::Closure);
        assert_eq!(helper.user_parameter_count, 1);
        let MonoCatNode::CatCurry { func, captures } = &module.graph.nodes[stage.construction]
        else {
            panic!("stage {ordinal} is not the actual Curry construction");
        };
        assert_eq!(*func, stage.helper);
        assert_eq!(
            captures.as_slice(),
            stage.applied_parameters.as_ref(),
            "environment-free root stages capture exactly the earlier whole parameters"
        );
        let protocol = module.callable_signatures.by_definition[stage.helper]
            .expect("ordinary derivation must sign every stage");
        let semantic = module.callable_signatures.semantic(protocol).unwrap();
        assert!(matches!(
            &module.callable_signatures.objects[semantic.domain],
            SemanticObject::I64
        ));
        protocols.push(protocol);
    }
    let first = module.callable_signatures.semantic(protocols[0]).unwrap();
    assert!(
        matches!(&module.callable_signatures.objects[first.codomain],
        SemanticObject::Callable(next) if *next == protocols[1])
    );
    let last = module.callable_signatures.semantic(protocols[1]).unwrap();
    assert!(matches!(
        &module.callable_signatures.objects[last.codomain],
        SemanticObject::I64
    ));

    for (&reference, &target) in &module.source_entry_references {
        assert_eq!(module.static_definition_targets[reference], Some(target));
        assert!(module.source_entries.contains_key(&target));
        assert!(matches!(
            &module.graph.nodes[reference],
            MonoCatNode::CatConstant(_)
        ));
    }
    for application in &module.source_applications {
        let mut previous = application.reference;
        assert_eq!(application.stage_calls.len(), application.actuals.len());
        for (index, &call) in application.stage_calls.iter().enumerate() {
            let MonoCatNode::CatEval { closure, arguments } = &module.graph.nodes[call] else {
                panic!("source application stage is not an Eval");
            };
            assert_eq!(*closure, previous);
            if application.actuals.is_empty() {
                assert!(arguments.is_empty());
                assert_eq!(module.graph.application_argument_counts[call], Some(0));
            } else {
                assert_eq!(arguments.as_slice(), &[application.actuals[index]]);
                assert_eq!(module.graph.application_argument_counts[call], Some(1));
            }
            previous = call;
        }
    }
    let direct: Vec<_> = module
        .source_applications
        .iter()
        .filter(|application| {
            module.source_entry_references.get(&application.reference) == Some(&declared)
        })
        .collect();
    let mut arities: Vec<_> = direct
        .iter()
        .map(|application| application.actuals.len())
        .collect();
    arities.sort_unstable();
    assert_eq!(arities.as_slice(), subject.direct_arities());
    assert!(
        direct
            .iter()
            .any(|application| application.source_owner == entry.source_binder),
        "actual self-reference must select the declared root"
    );

    assert_eq!(
        module.generated_let_bindings.len(),
        usize::from(subject.has_let())
    );
    if subject.has_let() {
        let binding = &module.generated_let_bindings[0];
        assert_eq!(binding.parameter_ordinal, 0);
        assert_eq!(binding.uses.len(), 1, "the source contains one q use");
        let partial: Vec<_> = direct
            .iter()
            .filter(|application| {
                application.actuals.len() == 1
                    && application.stage_calls.last() == Some(&binding.value)
            })
            .collect();
        assert_eq!(
            partial.len(),
            1,
            "Let initializer must be the actual proper-prefix result"
        );
        assert_eq!(partial[0].source_owner, binding.source_owner);
        assert_eq!(
            binding.source_owner == entry.source_binder,
            matches!(subject, Subject::InternalResidual)
        );
        let MonoCatNode::CatEval { closure, arguments } = &module.graph.nodes[binding.invocation]
        else {
            panic!("generated Let invocation is not an Eval");
        };
        assert_eq!(*closure, binding.construction);
        assert_eq!(arguments.as_slice(), &[binding.value]);
        let MonoCatNode::CatCurry { func, .. } = &module.graph.nodes[binding.construction] else {
            panic!("generated Let body is not an actual Curry");
        };
        assert_eq!(module.definitions[*func].user_parameter_count, 1);
        let residual_uses: Vec<_> = module
            .source_applications
            .iter()
            .filter(|application| binding.uses.contains(&application.reference))
            .collect();
        assert_eq!(residual_uses.len(), 1);
        assert_eq!(residual_uses[0].actuals.len(), 1);
        assert_eq!(residual_uses[0].source_owner, binding.source_owner);
    }
}

fn assert_complete_custody(
    before: &MonoCatModule,
    structures: &StructureGraph,
    returned: &SemanticallyTypedMonoCatProgram,
) {
    assert!(
        semantic_authority_parts_preserved_for_test(
            before,
            structures,
            returned.module(),
            returned.structures()
        ),
        "complete structural module/structure custody changed"
    );
    let after = returned.module();
    // Keep these explicit even after the exhaustive shared helper is extended.
    assert_eq!(before.source_root_binders, after.source_root_binders);
    assert_eq!(before.source_entries, after.source_entries);
    assert_eq!(
        before.source_entry_references,
        after.source_entry_references
    );
    assert_eq!(before.source_applications, after.source_applications);
    assert_eq!(before.generated_let_bindings, after.generated_let_bindings);
    assert_eq!(before.source_tail_transfers, after.source_tail_transfers);
    assert!(after.callable_topology.is_none());
    assert_source_context(after).unwrap();
}

fn prepare_one(subject: Subject, initial: i64, extended: bool) {
    let budget = if extended {
        "finite_semantic_test"
    } else {
        "default"
    };
    let expected_refusal = if matches!(subject, Subject::Mixed) {
        Some(("I2-P-A predecessor admission reservation", 12_582_912))
    } else {
        // LIMITS-DEFAULTS-32X: the raised default budget admits these subjects,
        // as the finite semantic test budget does.
        None
    };
    let source = acquire(subject, initial);
    assert_producer_tables(subject, source.module());
    // Comparison snapshots only: they never become a second typed owner.
    let before = source.module().clone();
    let structures = source.structures().clone();
    let mut session = selected_entry(source, None);
    if extended {
        semantic_test_budget(&mut session);
    }
    println!(
        "EI80_BUDGET case={} initial={initial} profile={budget} limits={:?}",
        subject.label(),
        session.limits
    );
    assert!(matches!(
        &session.source_mode,
        PrivateI2paSourceModeV1::Production
    ));
    assert_eq!(
        session.derivation_profile.mode(),
        EntryDerivationModeV1::EntryV1
    );
    assert_eq!(
        session.derivation_profile.meet_rule(),
        InvocationCompatibilityRule::V2
    );
    match session.prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            assert!(
                expected_refusal.is_none(),
                "default resource boundary changed; reassess disposition"
            );
            assert_complete_custody(&before, &structures, &prepared.source);
            assert_producer_tables(subject, prepared.source.module());
            assert!(
                prepared.behavior_witness.open_dependencies.is_empty(),
                "selected residual subjects must not leave an admitted Open dependency"
            );
            assert!(!prepared.behavior_witness.candidate_relations.is_empty());
            println!(
                "EI80_PREPARE case={} initial={initial} source=production_text profile=EntryV1 compatibility=V2 result=Prepared budget={budget} custody=complete raw_tables=graph_checked expected_scalar={} execution=NOT_RUN",
                subject.label(),
                subject.expected(initial)
            );
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            println!(
                "EI80_PREPARE case={} initial={initial} result=Rejected stage={:?} error={:?} blocked={} custody=checking",
                subject.label(),
                failure.stage,
                failure.error,
                failure.blocked.is_some()
            );
            assert_complete_custody(&before, &structures, &failure.source);
            println!(
                "EI80_PREPARE case={} initial={initial} source=production_text profile=EntryV1 compatibility=V2 result=Rejected stage={:?} error={:?} blocked={} custody=complete",
                subject.label(),
                failure.stage,
                failure.error,
                failure.blocked.is_some()
            );
            let (resource, limit) = expected_refusal.unwrap_or_else(|| {
                panic!(
                    "{}({initial}) finite semantic budget still refused: {:?} {:?}",
                    subject.label(),
                    failure.stage,
                    failure.error
                )
            });
            assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
            assert_eq!(
                failure.error,
                I2paErrorV1::ResourceLimitExceeded { resource, limit }
            );
            assert!(failure.blocked.is_none());
            println!(
                "EI80_SUPPORT case={} initial={initial} budget={budget} exact_resource_refusal=1 semantic_admission=NOT_ESTABLISHED custody=complete",
                subject.label()
            );
        }
    }
}

fn run_subject(subject: Subject) {
    std::thread::Builder::new()
        .name(format!("ei80_{}", subject.label()))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            for initial in [10, 20] {
                prepare_one(subject, initial, false);
                if !matches!(subject, Subject::Mixed) {
                    prepare_one(subject, initial, true);
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ei80_textual_tail_full_prepares_with_declared_stage_custody() {
    run_subject(Subject::Tail);
}
#[test]
fn ei80_textual_non_tail_full_prepares_with_declared_stage_custody() {
    run_subject(Subject::NonTail);
}
#[test]
fn ei80_textual_mixed_full_retains_fixed_reservation_refusal_and_custody() {
    run_subject(Subject::Mixed);
}
#[test]
fn ei80_textual_external_let_residual_prepares_with_exact_binding_custody() {
    run_subject(Subject::ExternalResidual);
}
#[test]
fn ei80_textual_internal_let_residual_prepares_with_exact_binding_custody() {
    run_subject(Subject::InternalResidual);
}

#[path = "ei80_transport_encoding_tests.rs"]
mod transport_encoding;

#[test]
fn n1_source_reservation_reaches_real_pre_f_gate_and_forward_continuation() {
    std::thread::Builder::new()
        .name("n1-reservation-boundaries".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            for refused in [true, false] {
                let (name, source) = if refused {
                    ("mixed_full", acquire(Subject::Mixed, 10))
                } else {
                    ("forward_call", typed_text(&TEXTUAL[1]).unwrap())
                };
                let before = source.module().clone();
                let structures = source.structures().clone();
                let mut session = selected_entry(source, None);
                let expected = paired_dimension_acquisition::complete::export_oracle_before_prepare_selected(
                    session.source.module(), &session.source_mode, EntryDerivationModeV1::EntryV1, &session.derivation_profile,
                );
                let trace = Rc::new(RefCell::new(paired_dimension_acquisition::complete::Trace::default()));
                session.reservation_observation = Some(trace.clone());
                assert_eq!(session.limits, I2paLimitsV1::default());
                match session.prepare() {
                    PrivateI2paPrepareResultV1::Rejected(failure) => {
                        println!("N1_PRE_F_REJECTION case={name} stage={:?} error={:?}", failure.stage, failure.error);
                        assert!(refused, "forward_call lost its default-budget continuation");
                        assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
                        assert_eq!(failure.error, I2paErrorV1::ResourceLimitExceeded {
                            resource: "I2-P-A predecessor admission reservation", limit: 12_582_912,
                        });
                        assert_complete_custody(&before, &structures, &failure.source);
                    }
                    PrivateI2paPrepareResultV1::Prepared(prepared) => {
                        assert!(!refused, "mixed subject no longer reaches its fixed-ceiling boundary");
                        assert_complete_custody(&before, &structures, &prepared.source);
                    }
                }
                let trace = trace.borrow();
                assert!(trace.checked, "earlier acquisition refusal is not the pre-F gate");
                assert_eq!(trace.computed, Some(expected));
                assert_eq!(trace.authorizer_operand, Some(expected));
                assert_eq!(trace.protected_entered, !refused);
                assert_eq!(trace.frozen_inputs_derived, !refused);
                assert_eq!(trace.frozen_inputs_validated, !refused);
                assert_eq!(trace.prospective_derived, !refused);
                if refused {
                    assert!(expected > 12_582_912);
                    assert!(trace.post_d_operand.is_none());
                } else {
                    assert!(expected <= 12_582_912);
                    assert_eq!(trace.post_d_operand, Some(expected));
                }
                println!("N1_RESERVATION {}", serde_json::json!({
                    "case":name, "computed":expected, "checked":trace.checked,
                    "authorizer":trace.authorizer_operand, "protected_entered":trace.protected_entered,
                    "frozen_inputs_derived":trace.frozen_inputs_derived,
                    "frozen_inputs_validated":trace.frozen_inputs_validated,
                    "prospective_derived":trace.prospective_derived,"post_d_operand":trace.post_d_operand,
                    "complete_custody":true,"independent_python_oracle":"PENDING",
                }));
            }
        }).unwrap().join().unwrap();
}

#[path = "ei80_textual_semantic_controls.rs"]
mod textual_semantic_controls;

#[test]
fn c3_seed_requery_refusal_restores_textual_source_before_reservation_issuance() {
    std::thread::Builder::new()
        .name("c3-seed-custody".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let source = acquire(Subject::InternalResidual, 10);
            let before = source.module().clone();
            let structures = source.structures().clone();
            let mut session = selected_entry(source, None);
            let options = paired_dimension_acquisition::complete::Options {
                mutation: paired_dimension_acquisition::complete::Mutation::B12SeedField,
                profile: session.derivation_profile.clone(),
                ..Default::default()
            };
            let trace = options.trace.clone();
            let terminal = Rc::new(RefCell::new(None));
            session.reservation = Some(options);
            session.terminal = Some(terminal.clone());
            let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
                panic!("forged seed reached an issuing path");
            };
            assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
            assert_eq!(
                failure.error,
                I2paErrorV1::AcquisitionCandidate(
                    paired_dimension_acquisition::FailureKind::SeedRequeryMismatch
                )
            );
            assert_complete_custody(&before, &structures, &failure.source);
            assert!(failure.blocked.is_none());
            let trace = trace.borrow();
            assert!(trace.b12_authorizer_operand.is_some());
            assert!(trace.computed.is_none() && !trace.checked);
            assert!(trace.authorizer_operand.is_none() && !trace.protected_entered);
            let spent = terminal.borrow().expect("terminal meter is retained");
            assert!(spent.source_records > 0 && spent.reconstruction_work > 0);
            assert!(spent.canonical_ordering_work > 0);
            println!(
                "C3_SEED_REFUSAL kind=SeedRequeryMismatch custody=complete issued=0 spent={spent:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
