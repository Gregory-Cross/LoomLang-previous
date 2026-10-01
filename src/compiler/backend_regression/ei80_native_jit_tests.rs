//! Declared recursion and residual application through the cfg(test) backend route.
//! Production requests independently require the UsageLinearity stop.

use super::*;
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::pipeline::{
    BackendRegressionPipeline, CompilerPipeline as ProductionCompilerPipeline,
    CompilerPipelineError, CompilerPipelineStage,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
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
    const ALL: [Self; 5] = [
        Self::Tail,
        Self::NonTail,
        Self::Mixed,
        Self::ExternalResidual,
        Self::InternalResidual,
    ];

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

    // Intentionally the same owned source corpus as the source-entry child.
    // Each route acquires its own fresh program; neither clones a sealed owner.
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
}

struct OwnedText(std::path::PathBuf);

impl Drop for OwnedText {
    fn drop(&mut self) {
        // Only the directory created by this acquisition is owned here.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn source_context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

fn acquire(subject: Subject, initial: i64, route: &str) -> MonomorphizedMonoCatProgram {
    acquire_text(subject.label(), initial, subject.source(initial), route)
}

fn acquire_text(
    label: &str,
    initial: i64,
    text: String,
    route: &str,
) -> MonomorphizedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let acquisition = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei80_backend_{}_{}",
        std::process::id(),
        acquisition
    ));
    std::fs::create_dir(&directory).expect("EI80 fixture must own a new directory");
    let _owned = OwnedText(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).expect("EI80 source write");
    let check_bytes = || assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    check_bytes();
    println!(
        "EI80_BACKEND_SOURCE case={} initial={initial} route={route} acquisition={acquisition} stage=Source.link begin=1",
        label
    );
    let program = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), source_context())
        .unwrap_or_else(|error| panic!("{}({initial}) {route} Source.link: {error:#}", label));
    check_bytes();
    assert_eq!(
        program.module().source_identity_context.as_ref(),
        Some(&source_context())
    );
    independently_validate_module_source_authority(program.module()).unwrap();
    println!(
        "EI80_BACKEND_SOURCE case={} initial={initial} route={route} acquisition={acquisition} stage=Source.link result=Monomorphized acquisitions=1",
        label
    );
    program
}

fn session() -> CompilationSession {
    CompilationSession::new(
        SelectedTarget::bootstrap_host(),
        CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
}

fn execute_one(subject: Subject, initial: i64) {
    let program = acquire(subject, initial, "BackendRegressionTestOnly");
    let mains: Vec<_> = program
        .module()
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == "main").then_some(id))
        .collect();
    assert_eq!(
        mains.len(),
        1,
        "owned source must have one main declaration"
    );
    let main = mains[0];
    assert_eq!(program.module().definitions[main].user_parameter_count, 0);
    let session = session();
    // No fixture signature installation, validate_existing, or repaired phase.
    let lowered = BackendRegressionPipeline::new(&session)
        .lower_to_lir(program)
        .unwrap_or_else(|error| {
            panic!(
                "{}({initial}) test-only lowering stage={:?}: {error:?}",
                subject.label(),
                error.stage()
            )
        });
    let module = lowered.into_lir();
    let entries: Vec<_> = module
        .functions
        .iter()
        .filter_map(|(id, function)| (function.source_def_id() == Some(main)).then_some(id))
        .collect();
    assert_eq!(
        entries.len(),
        1,
        "LIR entry must correspond to the acquired main DefId"
    );
    let entry = entries[0];
    assert!(module.functions[entry].abi_signature.params.is_empty());
    assert_eq!(module.functions[entry].abi_signature.returns.len(), 1);
    assert_eq!(
        module.functions[entry].abi_signature.returns[0].ty,
        LirType::I64
    );
    let expected = subject.expected(initial);
    {
        let mut interpreter = Interpreter::validate(&module).unwrap_or_else(|error| {
            eprintln!("EI80_LIR_VALIDATION_FAILURE {}({initial}):\n{}",
                subject.label(), crate::lir::printer::LirPrinter::print(&module));
            for (function_id, function) in module.functions.iter() {
                for (instruction_id, instruction) in function.instructions.iter() {
                    if let crate::lir::inst::Instruction::MakeEnvironment { plan, captures } = &instruction.operation {
                        eprintln!("EI80_CAPTURE_PLAN function={function_id:?} instruction={instruction_id:?} plan={:?}",
                            module.closure_planning.plans[*plan]);
                        for capture in captures {
                            let value = &function.values[*capture];
                            eprintln!("EI80_CAPTURE_VALUE {capture:?}: representation={:?} type={:?} ownership={:?} environment={:?} atom={:?}",
                                value.representation, value.lir_type, value.ownership,
                                value.environment_origin, value.ownership_atom.expand());
                        }
                    }
                }
            }
            panic!(
                "{}({initial}) interpreter validation: {error:?}",
                subject.label()
            )
        });
        let result = interpreter.call(entry, &[]).unwrap_or_else(|error| {
            panic!(
                "{}({initial}) interpreter execution: {error}",
                subject.label()
            )
        });
        assert_eq!(
            result.as_slice(),
            &[RuntimeValue::I64(expected)],
            "source equation must independently determine the scalar oracle"
        );
        interpreter
            .finish()
            .expect("EI80 scalar execution must release all owned environments");
    }
    println!(
        "EI80_EXECUTION case={} initial={initial} route=BackendRegressionTestOnly engine=Interpreter result={expected} ownership=finished",
        subject.label()
    );
    let target = module.selected_target.clone();
    let ownership = OwnershipValidatedLirModule::validate(module).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) ownership validation: {error:?}",
            subject.label()
        )
    });
    let legal = legalize_storage(ownership, &target).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) storage legalization: {error:?}",
            subject.label()
        )
    });
    let artifact = native_jit::compile(legal).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) native compilation: {error:?}",
            subject.label()
        )
    });
    assert_eq!(artifact.target(), &target);
    let native = artifact.invoke(entry, &[]).unwrap_or_else(|error| {
        panic!(
            "{}({initial}) native invocation: {error:?}",
            subject.label()
        )
    });
    assert_eq!(
        native,
        ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)])
    );
    assert!(artifact.audit(entry).expect("main native audit").verified);
    println!(
        "EI80_EXECUTION case={} initial={initial} route=BackendRegressionTestOnly engine=NativeJit result={expected} interpreter_agrees=1 production_authority=0",
        subject.label()
    );
}

fn assert_production_stop(subject: Subject, initial: i64) {
    let program = acquire(subject, initial, "ProductionCutoff");
    let session = session();
    let error = match ProductionCompilerPipeline::new(&session).lower_to_lir(program) {
        Ok(_) => panic!("EI80 must not publish production LIR before UsageLinearity"),
        Err(error) => error,
    };
    assert_eq!(
        error.stage(),
        CompilerPipelineStage::UsageLinearityAudit,
        "{}({initial}) must complete effect audit, not accept an earlier rejection: {error:?}",
        subject.label()
    );
    assert!(matches!(
        &error,
        CompilerPipelineError::UsageLinearityAuditUnavailable { .. }
    ));
    let audited = error
        .into_effect_audited()
        .expect("production cutoff must return completed effect audit");
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    println!(
        "EI80_PRODUCTION case={} initial={initial} result=UsageLinearityAuditUnavailable effect_audit=retained lir_published=0 native_execution=0",
        subject.label()
    );
}

fn run_subject(subject: Subject) {
    std::thread::Builder::new()
        .name(format!("ei80_native_{}", subject.label()))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            for initial in [10, 20] {
                execute_one(subject, initial);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ei80_native_textual_tail_full_matches_source_equation() {
    run_subject(Subject::Tail);
}
#[test]
fn ei80_native_textual_non_tail_full_matches_source_equation() {
    run_subject(Subject::NonTail);
}
#[test]
fn ei80_native_textual_mixed_full_matches_source_equation() {
    run_subject(Subject::Mixed);
}
#[test]
fn ei80_native_textual_external_let_residual_matches_source_equation() {
    run_subject(Subject::ExternalResidual);
}
#[test]
fn ei80_native_textual_internal_let_residual_matches_source_equation() {
    run_subject(Subject::InternalResidual);
}

#[test]
fn ei80_textual_production_requests_preserve_usage_linearity_stop() {
    std::thread::Builder::new()
        .name("ei80_production_cutoff".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            for subject in Subject::ALL {
                for initial in [10, 20] {
                    assert_production_stop(subject, initial);
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ei80_native_checked_argument_failure_releases_live_curried_residual() {
    use crate::lir::backend_legal::{BackendCleanupDisposition, BackendFailureSite};
    use crate::lir::provenance::CleanupAction;
    use crate::lir::status::BackendStatusIdentity;

    std::thread::Builder::new()
        .name("ei80_native_checked_argument_cleanup".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            // The first unary stage recur{10} allocates its residual before
            // evaluating the second actual. -MAX-1 is MIN; -MAX-2 overflows.
            // On the MIN control the second stage calls recur{10,0}, yielding 10.
            for delta in [1_i64, 2] {
                let text = format!(
                    "fn{{main, {{}}, recur{{10, sub{{sub{{0, 9223372036854775807}}, {delta}}}}}}}\n\
                     fn{{recur, {{a, n}}, if{{eq{{n, 0}}, a, recur{{a, 0}}}}}}\n"
                );
                let program = acquire_text("checked_argument_cleanup", delta, text,
                    "BackendRegressionTestOnly");
                let mains: Vec<_> = program.module().definitions.iter()
                    .filter_map(|(id, data)| (data.name == "main").then_some(id)).collect();
                assert_eq!(mains.len(), 1);
                let main = mains[0];
                let session = session();
                let module = BackendRegressionPipeline::new(&session)
                    .lower_to_lir(program).expect("EI80 checked argument lowering").into_lir();
                let entries: Vec<_> = module.functions.iter()
                    .filter_map(|(id, function)| (function.source_def_id() == Some(main)).then_some(id))
                    .collect();
                assert_eq!(entries.len(), 1);
                let entry = entries[0];
                assert!(module.functions[entry].abi_signature.params.is_empty());
                {
                    let mut interpreter = Interpreter::validate(&module).unwrap();
                    let result = interpreter.call(entry, &[]);
                    if delta == 1 {
                        assert_eq!(result.unwrap().as_slice(), &[RuntimeValue::I64(10)]);
                    } else {
                        assert_eq!(result.unwrap_err(), "Integer overflow");
                    }
                    let summary = interpreter.finish().expect("checked argument cleanup must finish");
                    assert_eq!(summary.live_heap_objects, 0);
                    assert_eq!(summary.live_root_tokens, 0);
                    assert_eq!(summary.total_allocations, summary.total_destructions);
                    if delta == 2 {
                        assert_eq!(summary.total_allocations, 1,
                            "failure must occur with the first-stage residual allocated");
                    }
                }
                let target = module.selected_target.clone();
                let legal = legalize_storage(OwnershipValidatedLirModule::validate(module).unwrap(),
                    &target).unwrap();
                let report = legal.cleanup_validation_report().functions[entry].as_ref().unwrap();
                let subtraction_bindings: Vec<_> = report.recoverable_instructions.iter()
                    .filter(|binding| match binding.backend_site {
                        BackendFailureSite::Instruction { instruction, .. } => matches!(
                            legal.functions[entry].instructions[instruction].operation,
                            BackendInstruction::ISubChecked { .. }),
                        BackendFailureSite::Terminal { .. } => false,
                    }).collect();
                assert_eq!(subtraction_bindings.len(), 2);
                let mut residual = None;
                let mut sites = Vec::new();
                for binding in subtraction_bindings {
                    assert_eq!(binding.statuses.as_ref(), [BackendStatusIdentity::IntegerOverflow]);
                    assert_eq!(binding.statuses[0].encode().unwrap(), 2);
                    let cleanup = binding.cleanup.as_ref().expect("live residual needs exact cleanup");
                    assert_eq!(cleanup.actions.len(), 1);
                    match (&cleanup.actions[0].logical_action, &cleanup.actions[0].physical) {
                        (CleanupAction::ReleaseAtom(logical),
                            BackendCleanupDisposition::EmittedRuntimeRelease { atom, operand, .. }) => {
                            assert_eq!(logical, atom);
                            assert_eq!(cleanup.dynamic_operands.as_ref(), [*operand]);
                            assert_eq!(legal.functions[entry].values[*operand].ownership_atom.expand(),
                                Some(*atom));
                            let exact = (*atom, *operand);
                            assert_eq!(*residual.get_or_insert(exact), exact,
                                "both subtractions must clean the same first-stage residual");
                        }
                        action => panic!("unexpected checked argument cleanup: {action:?}"),
                    }
                    sites.push(binding.backend_site);
                }
                let artifact = native_jit::compile(legal).unwrap();
                let emitted = artifact.cleanup_emission_report().functions[entry].as_ref().unwrap();
                for site in sites {
                    let exits: Vec<_> = emitted.failure_exits.iter()
                        .filter(|exit| exit.backend_site == site).collect();
                    assert_eq!(exits.len(), 1);
                    assert_eq!(exits[0].status, BackendStatusIdentity::IntegerOverflow);
                    assert_eq!(exits[0].status.encode().unwrap(), 2);
                    assert_eq!(exits[0].cleanup_actions, 1);
                }
                let sentinel = NativeScalar::I64(0x3c3c_1234_4321_3c3c);
                let mut output = [sentinel];
                let result = artifact.invoke_into(entry, &[], &mut output).unwrap();
                if delta == 1 {
                    assert_eq!(result, ExecutionOutcome::Returned(vec![NativeScalar::I64(10)]));
                    assert_eq!(output, [NativeScalar::I64(10)]);
                } else {
                    assert_eq!(result, ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow));
                    assert_eq!(output, [sentinel]);
                }
                let state = artifact.runtime_state();
                let allocated: Vec<_> = state.events.iter().filter_map(|event| match event {
                    NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
                    _ => None,
                }).collect();
                assert!(!allocated.is_empty(), "the source must materialize a live curried residual");
                if delta == 2 {
                    assert_eq!(allocated.len(), 1, "only the first stage executes before overflow");
                    let residual = allocated[0];
                    assert_eq!(state.events.iter().filter(|event| matches!(event,
                        NormalizedOwnershipEvent::Release { object } if *object == residual)).count(), 1);
                }
                for object in allocated {
                    assert_eq!(state.events.iter().filter(|event| matches!(event,
                        NormalizedOwnershipEvent::Free { object: freed } if *freed == object)).count(), 1);
                }
                assert_eq!(state.live_objects, 0);
                assert_eq!(state.live_roots, 0);
                assert_eq!(state.current_recursion_depth, 0);
                assert!(artifact.audit(entry).unwrap().verified);
                println!("EI80_CHECKED_ARGUMENT delta={delta} native={result:?} exact_subtraction_bindings=2 ownership=finished");
            }
        }).unwrap().join().unwrap();
}
