//! SPIKE (throwaway branch `cloud/first-native-run-spike-1`): the three
//! smallest programs through the PUBLIC route only.
//!
//! An integration test links the library as it is built without `cfg(test)`,
//! so no test-only path (`BackendRegressionPipeline`, the raw optimizer entry,
//! private fixtures) is reachable from this file.

use Loom::codegen::native_jit::{ExecutionOutcome, NativeClosureOutcome, NativeScalar};
use Loom::compiler::linker::Linker;
use Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use Loom::compiler::pipeline::{CompilationSession, CompilerPipeline};
use Loom::lir::interpreter::{Interpreter, RuntimeValue};
use Loom::pcg::mono_cat_node::MonoCatNode;

/// The LIR interpreter represents a Bool as I64 0 or 1.
fn to_runtime(value: &NativeScalar) -> RuntimeValue {
    match value {
        NativeScalar::I64(value) => RuntimeValue::I64(*value),
        NativeScalar::Bool(value) => RuntimeValue::I64(i64::from(*value)),
    }
}

struct Case {
    name: &'static str,
    text: &'static str,
    runs: Vec<(Vec<NativeScalar>, Vec<NativeScalar>)>,
}

fn cases() -> Vec<Case> {
    use NativeScalar::{Bool, I64};
    vec![
        Case {
            name: "constant",
            text: "fn{main, {}, 42}",
            runs: vec![(vec![], vec![I64(42)])],
        },
        Case {
            name: "product",
            text: "fn{main,{x,b},{add_wrapping{x,1},not{b}}}",
            runs: vec![
                (vec![I64(41), Bool(true)], vec![I64(42), Bool(false)]),
                (vec![I64(-1), Bool(false)], vec![I64(0), Bool(true)]),
                (vec![I64(i64::MAX), Bool(false)], vec![I64(i64::MIN), Bool(true)]),
            ],
        },
        Case {
            name: "scalar",
            text: "fn{main,{x},let{next,add_wrapping{x,1},add_wrapping{next,x}}}",
            runs: vec![
                (vec![I64(20)], vec![I64(41)]),
                (vec![I64(0)], vec![I64(1)]),
                (vec![I64(i64::MAX)], vec![I64(-1)]),
            ],
        },
    ]
}

fn link(case: &Case) -> MonomorphizedMonoCatProgram {
    let directory = std::env::temp_dir().join(format!(
        "loom_first_native_run_{}_{}",
        std::process::id(),
        case.name
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{}.loom", case.name));
    std::fs::write(&path, case.text).unwrap();
    let program = Linker::new()
        .link_unclassified(path.to_str().unwrap())
        .unwrap_or_else(|error| panic!("{}: link: {error:#}", case.name));
    let _ = std::fs::remove_dir_all(&directory);
    program
}

fn run_case(case: &Case) {
    let program = link(case);
    let module = program.module();
    let (main, main_data) = module
        .definitions
        .iter()
        .find(|(_, data)| data.name == "main")
        .expect("exactly one main");
    let body = match &module.graph.nodes[main_data.root] {
        MonoCatNode::CatCurry { func, .. } => Some(*func),
        _ => None,
    };
    println!(
        "SPIKE_SOURCE case={} definitions={} nodes={} main_parameters={} main_root={:?}",
        case.name,
        module.definitions.len(),
        module.graph.nodes.len(),
        main_data.user_parameter_count,
        module.graph.nodes[main_data.root],
    );

    for (id, data) in module.definitions.iter() {
        println!(
            "SPIKE_DEFINITION case={} id={id:?} name={} kind={:?} parameters={} root={:?}",
            case.name, data.name, data.kind, data.user_parameter_count, data.root
        );
    }
    for (id, node) in module.graph.nodes.iter() {
        println!("SPIKE_NODE case={} id={id:?} node={node:?}", case.name);
    }
    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session);
    let effect_audited = pipeline
        .audit_effects(program)
        .unwrap_or_else(|error| panic!("{}: EffectAudit: {error:?}", case.name));
    println!(
        "SPIKE_EFFECT_AUDITED case={} components={} bindings={} final_records={}",
        case.name,
        effect_audited.completed_component_count(),
        effect_audited.definition_binding_count(),
        effect_audited.final_record_count(),
    );
    let usage_audited = pipeline
        .audit_usage(effect_audited)
        .unwrap_or_else(|refused| panic!("{}: usage audit refused: {:?}", case.name, refused.refusal));
    println!("SPIKE_USAGE_AUDITED case={} report={:?}", case.name, usage_audited.report());
    let lowered = pipeline
        .lower_usage_audited(usage_audited)
        .unwrap_or_else(|error| panic!("{}: stage {:?}: {error:?}", case.name, error.stage()));
    let entry = lowered
        .lir()
        .functions
        .iter()
        .find(|(_, function)| function.source_def_id() == Some(main))
        .map(|(id, _)| id)
        .expect("main lowers to one LIR function");
    let functions = lowered.lir().functions.len();
    // Second engine: the same published LIR in the LIR interpreter. A curried
    // main is applied one argument per stage, as the existing demo runner does.
    let mut interpreted = Vec::new();
    {
        let mut interpreter = Interpreter::validate(lowered.lir())
            .unwrap_or_else(|error| panic!("{}: interpreter validation: {error}", case.name));
        for (arguments, _) in &case.runs {
            let initial = interpreter
                .call(entry, &[])
                .unwrap_or_else(|error| panic!("{}: interpreter initializer: {error}", case.name));
            let values = if body.is_none() {
                initial.to_vec()
            } else {
                let mut environment = match initial.as_slice() {
                    [RuntimeValue::Environment(environment)] => *environment,
                    other => panic!("{}: initializer returned {other:?}", case.name),
                };
                let mut last = None;
                for (stage, argument) in arguments.iter().enumerate() {
                    let RuntimeValue::Function(code) =
                        interpreter.heap.environments[environment].captures[0]
                    else {
                        panic!("{}: stage {stage} closure has no code", case.name)
                    };
                    let values = interpreter
                        .call(code, &[RuntimeValue::Environment(environment), to_runtime(argument)])
                        .unwrap_or_else(|error| panic!("{}: interpreter stage {stage}: {error}", case.name));
                    if stage + 1 == arguments.len() {
                        last = Some(values.to_vec());
                    } else {
                        environment = match values.as_slice() {
                            [RuntimeValue::Environment(next)] => *next,
                            other => panic!("{}: stage {stage} returned {other:?}", case.name),
                        };
                    }
                }
                last.expect("at least one argument")
            };
            interpreted.push(values);
        }
    }
    let validated = lowered
        .validate_lir()
        .unwrap_or_else(|error| panic!("{}: LIR validation: {error:?}", case.name));
    let legal = validated
        .legalize()
        .unwrap_or_else(|error| panic!("{}: legalization: {error:?}", case.name));
    let native = legal
        .compile_jit()
        .unwrap_or_else(|error| panic!("{}: native compilation: {error:?}", case.name));
    let artifact = native.jit_artifact();
    for ((arguments, expected), interpreted) in case.runs.iter().zip(&interpreted) {
        let outcome = match body {
            None => artifact
                .invoke(entry, arguments)
                .unwrap_or_else(|error| panic!("{}: invoke: {error:?}", case.name)),
            Some(_) => {
                // A curried main: one argument per stage, natively.
                let mut closure = match artifact
                    .create_closure(entry, &[])
                    .unwrap_or_else(|error| panic!("{}: create_closure: {error:?}", case.name))
                {
                    NativeClosureOutcome::Returned(handle) => handle,
                    other => panic!("{}: initializer did not return a closure: {other:?}", case.name),
                };
                let (last, leading) = arguments.split_last().expect("at least one argument");
                for argument in leading {
                    closure = match closure
                        .invoke_closure(std::slice::from_ref(argument))
                        .unwrap_or_else(|error| panic!("{}: stage invoke: {error:?}", case.name))
                    {
                        NativeClosureOutcome::Returned(handle) => handle,
                        other => panic!("{}: stage did not return a closure: {other:?}", case.name),
                    };
                }
                closure
                    .invoke(std::slice::from_ref(last))
                    .unwrap_or_else(|error| panic!("{}: closure invoke: {error:?}", case.name))
            }
        };
        let expected_interpreted: Vec<RuntimeValue> = expected.iter().map(to_runtime).collect();
        println!(
            "SPIKE_NATIVE case={} route=public lir_functions={functions} arguments={arguments:?} outcome={outcome:?} interpreter={interpreted:?}",
            case.name
        );
        assert_eq!(
            outcome,
            ExecutionOutcome::Returned(expected.clone()),
            "{} native result",
            case.name
        );
        assert_eq!(interpreted, &expected_interpreted, "{} interpreter result", case.name);
    }
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0, "{} leaked objects", case.name);
    assert_eq!(state.live_roots, 0, "{} leaked roots", case.name);
    // The canonical one-step public entry composes the same chain.
    let session = CompilationSession::host_default();
    let native = CompilerPipeline::new(&session)
        .compile_jit(link(case))
        .unwrap_or_else(|error| panic!("{}: CompilerPipeline::compile_jit: {error:?}", case.name));
    println!(
        "SPIKE_COMPILE_JIT case={} one_step=ok disposition={:?}",
        case.name,
        native.optimization_reports().disposition()
    );
}

fn run_named(name: &str) {
    let case = cases().into_iter().find(|case| case.name == name).unwrap();
    // Same 64 MiB worker stack the regression tests use for compilation.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || run_case(&case))
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn constant_runs_natively_through_the_public_route() {
    run_named("constant");
}

#[test]
fn product_runs_natively_through_the_public_route() {
    run_named("product");
}

#[test]
fn scalar_runs_natively_through_the_public_route() {
    run_named("scalar");
}

#[test]
fn usage_spike_still_refuses_programs_outside_its_profile() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            for (name, text) in [
                ("branch", "fn{main,{x},if{eq{x,0},1,2}}"),
                ("call", "fn{main,{x},helper{x}}\nfn{helper,{y},add_wrapping{y,1}}"),
                ("checked_add", "fn{main,{x},add{x,1}}"),
            ] {
                let case = Case {
                    name,
                    text,
                    runs: vec![],
                };
                let program = link(&case);
                let session = CompilationSession::host_default();
                let pipeline = CompilerPipeline::new(&session);
                match pipeline.audit_effects(program) {
                    Err(error) => println!("SPIKE_REFUSAL case={name} stage=EffectAudit error={error:?}"),
                    Ok(effect_audited) => match pipeline.audit_usage(effect_audited) {
                        Ok(usage) => panic!("{name}: the spike must refuse, but admitted {:?}", usage.report()),
                        Err(refused) => println!("SPIKE_REFUSAL case={name} refusal={:?}", refused.refusal),
                    },
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
