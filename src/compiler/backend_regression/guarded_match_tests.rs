//! A0 textual guarded-match backend regressions; test-only execution authority.
//! These controls do not adopt guards into a profile or enable production LIR.
//! Source-derived expected values/failures are explicit, independent oracles.

use crate::codegen::native_jit::{self, ExecutionOutcome, NativeScalar, NativeTrapCode};
use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::pipeline::{
    BackendRegressionPipeline, CompilationSession, CompilerPipeline, CompilerPipelineError,
    CompilerPipelineStage, EffectAuditPipelineStage,
};
use crate::compiler::storage_legalizer::legalize_storage;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::status::BackendStatusIdentity;
use crate::lir::types::LirType;
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug)]
enum Expected {
    Value(i64),
    IntegerDivisionByZero,
    IntegerOverflow,
}

struct Control {
    label: &'static str,
    text: String,
    expected: Expected,
}

fn unary(label: &'static str, x: i64, body: &str, expected: Expected) -> Control {
    Control {
        label,
        text: format!("fn{{main, {{}}, f{{{x}}}}}\nfn{{f, {{x}}, {body}}}\n"),
        expected,
    }
}

fn controls() -> Vec<Control> {
    use Expected::{IntegerDivisionByZero, IntegerOverflow, Value};
    // Every guarded arm below has a following literal arm. The last wildcard
    // stays the fallback; these are the actual §8.1 subjects, not SC-OUT.
    let sc = "match{x, case{1, eq{div{10, sub{x, 2}}, 0}, 10}, case{2, 20}, case{_, 0}}";
    let guard_fail = "match{x, case{1, eq{div{10, sub{x, 1}}, 0}, 10}, case{2, 20}, case{_, 0}}";
    let order = "match{add{x, 9223372036854775807}, case{1, eq{div{10, sub{x, 1}}, 0}, 10}, case{2, 20}, case{_, 0}}";
    let dead = "match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{_, div{1, 0}}}";
    let mut rows = vec![
        unary("SC-SKIP/x=2", 2, sc, Value(20)),
        unary("SC-FALSE/x=1", 1, sc, Value(0)),
        unary("SC-MISS/x=3", 3, sc, Value(0)),
        unary(
            "SC-TRUE/x=1",
            1,
            "match{x, case{1, eq{div{10, x}, 10}, 10}, case{2, 20}, case{_, 0}}",
            Value(10),
        ),
        unary("SC-FAIL/x=1", 1, guard_fail, IntegerDivisionByZero),
        unary("SC-FAIL/skip-x=2", 2, guard_fail, Value(20)),
        // Both add-overflow and guard division-by-zero are possible at x=1.
        // IntegerOverflow is the independent first-failure oracle.
        unary("EO-1/x=1", 1, order, IntegerOverflow),
        unary("EO-1/x=0", 0, order, Value(0)),
        unary("DF/dead-x=1", 1, dead, Value(10)),
        unary("DF/dead-x=2", 2, dead, Value(20)),
        unary("DF/reached-x=3", 3, dead, IntegerDivisionByZero),
    ];
    for (label, x, b, expected) in [
        ("OWN-ATOM/true", 1, 1, Value(10)),
        ("OWN-ATOM/false", 1, 0, Value(0)),
        ("OWN-ATOM/skip", 2, 0, Value(20)),
    ] {
        rows.push(Control {
            label,
            text: format!(
                "fn{{main, {{}}, f{{{x}, eq{{{b}, 1}}}}}}\n\
                 fn{{f, {{x, b}}, match{{x, case{{1, b, 10}}, case{{2, 20}}, case{{_, 0}}}}}}\n"
            ),
            expected,
        });
    }
    rows.push(Control {
        label: "TCO-1/recursive-tail-fallback",
        text: "fn{main, {}, loop{5}}\n\
               fn{loop, {n}, match{n, case{0, eq{n, 0}, 0}, case{1, 1}, case{_, loop{sub{n, 1}}}}}\n".into(),
        expected: Value(1),
    });
    rows
}

struct OwnedText(std::path::PathBuf);

impl Drop for OwnedText {
    fn drop(&mut self) {
        // This acquisition created this exact directory; no shared fixture path.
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

fn acquire(row: &Control, route: &str) -> MonomorphizedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let acquisition = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_a0_guarded_match_{}_{}",
        std::process::id(),
        acquisition,
    ));
    std::fs::create_dir(&directory).expect("A0 fixture must own a new directory");
    let _owned = OwnedText(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, row.text.as_bytes()).expect("A0 source write");
    let check_bytes = || assert_eq!(std::fs::read(&path).unwrap(), row.text.as_bytes());
    check_bytes();
    let program = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), source_context())
        .unwrap_or_else(|error| panic!("{} {route} Source.link: {error:#}", row.label));
    check_bytes();
    assert_eq!(
        program.module().source_identity_context.as_ref(),
        Some(&source_context())
    );
    independently_validate_module_source_authority(program.module()).unwrap();
    println!(
        "A0_SOURCE case={} route={route} acquisition={acquisition} stage=Monomorphized text={:?}",
        row.label, row.text,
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

fn execute(row: &Control) {
    let program = acquire(row, "BackendRegressionTestOnly");
    let mains: Vec<_> = program
        .module()
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == "main").then_some(id))
        .collect();
    assert_eq!(mains.len(), 1, "{} must own exactly one main", row.label);
    let main = mains[0];
    assert_eq!(program.module().definitions[main].user_parameter_count, 0);
    let session = session();
    // The established cfg(test) route; no synthetic signatures, repaired phase,
    // validate_existing, or production UsageLinearity implementation.
    let module = BackendRegressionPipeline::new(&session)
        .lower_to_lir(program)
        .unwrap_or_else(|error| panic!("{} stage={:?}: {error:?}", row.label, error.stage()))
        .into_lir();
    let entries: Vec<_> = module
        .functions
        .iter()
        .filter_map(|(id, function)| (function.source_def_id() == Some(main)).then_some(id))
        .collect();
    assert_eq!(
        entries.len(),
        1,
        "{} must lower its acquired main",
        row.label
    );
    let entry = entries[0];
    assert!(module.functions[entry].abi_signature.params.is_empty());
    assert_eq!(module.functions[entry].abi_signature.returns.len(), 1);
    assert_eq!(
        module.functions[entry].abi_signature.returns[0].ty,
        LirType::I64
    );
    {
        // Existing LIR interpreter is a second execution engine, not a new model
        // of guarded match. Both engines are compared to the explicit oracle.
        let mut interpreter = Interpreter::validate(&module)
            .unwrap_or_else(|error| panic!("{} interpreter validation: {error:?}", row.label));
        let actual = interpreter.call(entry, &[]);
        match row.expected {
            Expected::Value(value) => assert_eq!(
                actual
                    .unwrap_or_else(|error| panic!("{} interpreter: {error}", row.label))
                    .as_slice(),
                &[RuntimeValue::I64(value)],
                "{} explicit value oracle",
                row.label,
            ),
            Expected::IntegerDivisionByZero => assert_eq!(
                actual.unwrap_err(),
                "Division by zero",
                "{} named failure",
                row.label,
            ),
            Expected::IntegerOverflow => assert_eq!(
                actual.unwrap_err(),
                "Integer overflow",
                "{} first failure",
                row.label,
            ),
        }
        let finished = interpreter
            .finish()
            .expect("A0 interpreter ownership must finish");
        assert_eq!(finished.live_heap_objects, 0);
        assert_eq!(finished.live_root_tokens, 0);
        assert_eq!(finished.total_allocations, finished.total_destructions);
    }
    let target = module.selected_target.clone();
    let ownership = OwnershipValidatedLirModule::validate(module)
        .unwrap_or_else(|error| panic!("{} ownership validation: {error:?}", row.label));
    let legal = legalize_storage(ownership, &target)
        .unwrap_or_else(|error| panic!("{} legalization: {error:?}", row.label));
    let artifact = native_jit::compile(legal)
        .unwrap_or_else(|error| panic!("{} native compilation: {error:?}", row.label));
    assert_eq!(artifact.target(), &target);
    let failure = match row.expected {
        Expected::Value(_) => None,
        Expected::IntegerDivisionByZero => Some((
            BackendStatusIdentity::IntegerDivisionByZero,
            NativeTrapCode::IntegerDivisionByZero,
        )),
        Expected::IntegerOverflow => Some((
            BackendStatusIdentity::IntegerOverflow,
            NativeTrapCode::IntegerOverflow,
        )),
    };
    if let Some((status, _)) = failure {
        status
            .encode()
            .expect("failure must have an established ABI encoding");
        assert!(
            artifact
                .cleanup_emission_report()
                .functions
                .iter()
                .any(|(_, report)| {
                    report.as_ref().is_some_and(|report| {
                        report
                            .failure_exits
                            .iter()
                            .any(|exit| exit.status == status)
                    })
                }),
            "{} must emit a validated named status exit",
            row.label
        );
    }
    // invoke_into decodes the generated status; it does not expose unchecked
    // function pointers or rely on hardware division/overflow traps.
    let sentinel = NativeScalar::I64(0x3c3c_1234_4321_3c3c);
    let mut output = [sentinel];
    let actual = artifact
        .invoke_into(entry, &[], &mut output)
        .unwrap_or_else(|error| panic!("{} native invocation: {error:?}", row.label));
    match row.expected {
        Expected::Value(value) => {
            assert_eq!(
                actual,
                ExecutionOutcome::Returned(vec![NativeScalar::I64(value)]),
                "{} explicit native value oracle",
                row.label
            );
            assert_eq!(output, [NativeScalar::I64(value)]);
        }
        Expected::IntegerDivisionByZero | Expected::IntegerOverflow => {
            assert_eq!(
                actual,
                ExecutionOutcome::Trapped(failure.unwrap().1),
                "{} exact native status oracle",
                row.label
            );
            assert_eq!(
                output,
                [sentinel],
                "{} failure must preserve output",
                row.label
            );
        }
    }
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert_eq!(state.current_recursion_depth, 0);
    assert!(artifact.audit(entry).expect("A0 main audit").verified);
    println!(
        "A0_RUNTIME case={} route=BackendRegressionTestOnly expected={:?} native={actual:?} interpreter_agrees=1 production_authority=0",
        row.label, row.expected,
    );
}

fn assert_production_stop(row: &Control) {
    // Acquire a fresh owner; no sealed program is cloned across routes.
    let program = acquire(row, "ProductionCutoff");
    let session = session();
    let error = match CompilerPipeline::new(&session).lower_to_lir(program) {
        Ok(_) => panic!("A0 must not publish production LIR before UsageLinearity"),
        Err(error) => error,
    };
    assert_eq!(
        error.stage(),
        CompilerPipelineStage::UsageLinearityAudit,
        "{} production must reach the intended cutoff: {error:?}",
        row.label
    );
    assert!(matches!(
        &error,
        CompilerPipelineError::UsageLinearityAuditUnavailable { .. }
    ));
    let audited = error
        .into_effect_audited()
        .expect("A0 cutoff retains completed effect audit");
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    println!(
        "A0_PRODUCTION case={} result=UsageLinearityAuditUnavailable lir_published=0",
        row.label
    );
}

fn assert_recursive_preexisting_effect_stop(row: &Control) {
    // Native paired execution against unchanged EI84 reproduces this earlier
    // boundary. Backend success is not production effect-audit authority.
    let program = acquire(row, "ProductionRecursiveBoundary");
    let session = session();
    let error = match CompilerPipeline::new(&session).lower_to_lir(program) {
        Ok(_) => panic!("recursive match unexpectedly published production LIR"),
        Err(error) => error,
    };
    let CompilerPipelineError::EffectAudit(error) = error else {
        panic!("{} wrong production boundary: {error:?}", row.label);
    };
    assert_eq!(error.stage(), EffectAuditPipelineStage::CallableResolution);
    assert_eq!(
        error.to_string(),
        "effect-audit pipeline failed during CallableResolution: combined EA-3C/EA-3D control resolution failed: Iterate capture prefix or evolving-state authority is inconsistent"
    );
    println!(
        "A0_PRODUCTION case={} result=EffectAudit.CallableResolution detail=IterateCaptureStateMismatch predecessor_reproduced=1 lir_published=0",
        row.label
    );
}

#[test]
fn guarded_match_textual_backend_controls_preserve_outcomes_and_production_stop() {
    // One test, one 64 MiB worker, all acquisitions and invocations serial.
    std::thread::Builder::new()
        .name("a0_guarded_match_backend".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let rows = controls();
            assert_eq!(
                rows.len(),
                15,
                "A0 control enumeration must not shrink silently"
            );
            for row in &rows {
                execute(row);
            }
            // Keep the actual two production boundaries distinct. The recursive
            // fixture does not reach UsageLinearity in the predecessor either.
            assert_production_stop(&rows[0]);
            assert_recursive_preexisting_effect_stop(rows.last().unwrap());
        })
        .unwrap()
        .join()
        .unwrap();
}
