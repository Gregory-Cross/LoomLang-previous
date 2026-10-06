//! Owner-requested live demo runner on the private backend-regression route.
//!
//! TEST-ONLY. `backend_regression` is compiled only under `cfg(test)`. This
//! module adds no binary, feature, flag, environment switch in a production
//! build or public API. Its two tests are `#[ignore]` and do nothing unless
//! `LOOM_DEMO_SOURCE` names a source file (image mode also needs
//! `LOOM_DEMO_IMAGE`). The test route bypasses production
//! EffectAudit and the unavailable UsageLinearity audit. The ordinary
//! production pipeline is observed separately and is never joined to it.

use crate::codegen::native_jit::{
    ExecutionOutcome, NativeClosureHandle, NativeClosureOutcome, NativeRuntimeState, NativeScalar,
};
use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::pipeline::{
    BackendRegressionPipeline, CompilationSession, CompilerPipeline, CompilerPipelineError,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::FunctionOrigin;
use crate::lir::ids::LirFunctionId;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::module::LirModule;
use crate::lir::types::LirType;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

const DISCLOSURE: &str = "\
DISCLOSURE: These are small Loom programs run through an internal, test-only
native route that exists only in the compiler's test build. That route bypasses
the production EffectAudit and the not-yet-implemented UsageLinearity audit. It
still performs semantic-signature derivation, LIR ownership validation, storage
legalization and native backend validation. The results show specific backend
behaviour on these programs. They are not Loom's supported checked compilation
path and not a language guarantee. The optimizer is off. No performance
comparison is claimed. The ordinary production pipeline's own stop for the same
source is printed separately below.";

/// Caller-visible output sentinel, as in the EI80 and A0 regressions.
const SENTINEL: i64 = 0x3c3c_1234_4321_3c3c;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallShape {
    /// A zero-parameter `main` returning scalars, invoked once (EI80 shape).
    Main,
    /// A named declaration whose closure entry takes every argument at once.
    Direct,
    /// A named declaration applied one argument per closure stage.
    Curried,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Acquisition {
    /// EI80/A0 acquisition with an explicit source-identity context.
    SourceIdentity,
    /// The older `link_unclassified` acquisition used by `native_jit::lower`.
    Legacy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Returned(Vec<String>),
    Failed(String),
}

impl std::fmt::Display for Outcome {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Returned(values) => write!(formatter, "returned [{}]", values.join(", ")),
            Self::Failed(status) => write!(formatter, "failed with {status}"),
        }
    }
}

#[derive(Debug)]
struct DemoRequest {
    source_path: String,
    text: String,
    shape: CallShape,
    entry: String,
    args: Vec<i64>,
    expect: Option<Outcome>,
    acquisition: Acquisition,
}

fn parse_i64(token: &str) -> i64 {
    match token.trim() {
        "MAX" | "i64::MAX" => i64::MAX,
        "MIN" | "i64::MIN" => i64::MIN,
        other => other
            .parse()
            .unwrap_or_else(|error| panic!("demo argument {other:?} is not an i64: {error}")),
    }
}

fn parse_list(text: &str) -> Vec<i64> {
    if text.trim().is_empty() {
        Vec::new()
    } else {
        text.split(',').map(parse_i64).collect()
    }
}

fn parse_expect(text: &str) -> Outcome {
    match text.trim().strip_prefix("trap:") {
        Some(status) => Outcome::Failed(status.trim().to_string()),
        None => Outcome::Returned(
            parse_list(text)
                .into_iter()
                .map(|value| value.to_string())
                .collect(),
        ),
    }
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn request_from_environment() -> Option<DemoRequest> {
    let source_path = variable("LOOM_DEMO_SOURCE")?;
    let shape = match variable("LOOM_DEMO_CALL").as_deref().unwrap_or("main") {
        "main" => CallShape::Main,
        "direct" => CallShape::Direct,
        "curried" => CallShape::Curried,
        other => panic!("LOOM_DEMO_CALL must be main, direct or curried, not {other:?}"),
    };
    let acquisition = match variable("LOOM_DEMO_ACQUISITION")
        .as_deref()
        .unwrap_or("source-identity")
    {
        "source-identity" => Acquisition::SourceIdentity,
        "legacy" => Acquisition::Legacy,
        other => panic!("LOOM_DEMO_ACQUISITION must be source-identity or legacy, not {other:?}"),
    };
    let args = parse_list(&variable("LOOM_DEMO_ARGS").unwrap_or_default());
    match shape {
        CallShape::Main => assert!(args.is_empty(), "LOOM_DEMO_CALL=main takes no arguments"),
        CallShape::Direct => {}
        CallShape::Curried => assert!(!args.is_empty(), "curried calls need arguments"),
    }
    let text = std::fs::read_to_string(&source_path)
        .unwrap_or_else(|error| panic!("cannot read LOOM_DEMO_SOURCE {source_path:?}: {error}"));
    Some(DemoRequest {
        source_path,
        text,
        shape,
        entry: variable("LOOM_DEMO_ENTRY").unwrap_or_else(|| "main".into()),
        args,
        expect: variable("LOOM_DEMO_EXPECT").map(|text| parse_expect(&text)),
        acquisition,
    })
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

/// EI80-style acquisition: a fresh owned copy of the requested bytes for
/// each route, so neither route reuses the other's program.
fn acquire(request: &DemoRequest, route: &str) -> MonomorphizedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let acquisition = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_demo_runner_{}_{}",
        std::process::id(),
        acquisition
    ));
    std::fs::create_dir(&directory).expect("demo acquisition must own a new directory");
    let _owned = OwnedText(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, request.text.as_bytes()).expect("demo source write");
    let check_bytes = || assert_eq!(std::fs::read(&path).unwrap(), request.text.as_bytes());
    check_bytes();
    let path = path.to_str().unwrap();
    let program = match request.acquisition {
        Acquisition::SourceIdentity => {
            let program = Linker::new()
                .link_unclassified_with_source_identity(path, source_context())
                .unwrap_or_else(|error| panic!("{route} Source.link: {error:#}"));
            assert_eq!(
                program.module().source_identity_context.as_ref(),
                Some(&source_context())
            );
            independently_validate_module_source_authority(program.module()).unwrap();
            program
        }
        Acquisition::Legacy => Linker::new()
            .link_unclassified(path)
            .unwrap_or_else(|error| panic!("{route} Source.link: {error:#}")),
    };
    check_bytes();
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

fn observe_production(request: &DemoRequest) {
    println!();
    println!(
        "[PRODUCTION PIPELINE] separate observation: fresh acquisition, CompilerPipeline::lower_to_lir"
    );
    let program = acquire(request, "ProductionObservation");
    let error = match CompilerPipeline::new(&session()).lower_to_lir(program) {
        Ok(_) => panic!("production published LIR before UsageLinearity; stop the demo and report"),
        Err(error) => error,
    };
    match &error {
        CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited } => println!(
            "  stopped at {:?}: EffectAudit completed (identity {} bytes, evidence manifest {} bytes); no LIR published, nothing executed",
            error.stage(),
            effect_audited.program_identity_bytes().len(),
            effect_audited.evidence_manifest_bytes().len(),
        ),
        other => {
            println!(
                "  stopped at {:?}, before UsageLinearity: {other}",
                error.stage()
            );
            let mut source = std::error::Error::source(other);
            while let Some(cause) = source {
                println!("    caused by: {cause}");
                source = cause.source();
            }
        }
    }
}

fn interpreter_failure(message: &str) -> String {
    match message {
        "Integer overflow" => "IntegerOverflow".into(),
        "Division by zero" => "IntegerDivisionByZero".into(),
        other => format!("InterpreterError({other})"),
    }
}

fn runtime_values(values: &[RuntimeValue]) -> Outcome {
    Outcome::Returned(
        values
            .iter()
            .map(|value| match value {
                RuntimeValue::I64(value) => value.to_string(),
                other => format!("{other:?}"),
            })
            .collect(),
    )
}

fn native_values(outcome: ExecutionOutcome) -> Outcome {
    match outcome {
        ExecutionOutcome::Returned(values) => Outcome::Returned(
            values
                .iter()
                .map(|value| match value {
                    NativeScalar::I64(value) => value.to_string(),
                    NativeScalar::Bool(value) => value.to_string(),
                })
                .collect(),
        ),
        ExecutionOutcome::Trapped(code) => Outcome::Failed(format!("{code:?}")),
    }
}

/// Runs the LIR interpreter. Returns its outcome and, for `Direct`, the
/// closure entry discovered from the initializer's environment.
fn interpret(
    module: &LirModule,
    request: &DemoRequest,
    function: LirFunctionId,
) -> (Outcome, Option<LirFunctionId>) {
    let mut interpreter = Interpreter::validate(module)
        .unwrap_or_else(|error| panic!("interpreter validation: {error}"));
    let mut direct_entry = None;
    let outcome = match request.shape {
        CallShape::Main => match interpreter.call(function, &[]) {
            Ok(values) => runtime_values(&values),
            Err(error) => Outcome::Failed(interpreter_failure(&error)),
        },
        CallShape::Direct => {
            let initialized = interpreter.call(function, &[]).unwrap();
            let RuntimeValue::Environment(environment) = initialized[0] else {
                panic!("{} initializer did not return a closure", request.entry)
            };
            let RuntimeValue::Function(entry) =
                interpreter.heap.environments[environment].captures[0]
            else {
                panic!("{} closure has no code", request.entry)
            };
            direct_entry = Some(entry);
            let mut call = vec![RuntimeValue::Environment(environment)];
            call.extend(request.args.iter().copied().map(RuntimeValue::I64));
            match interpreter.call(entry, &call) {
                Ok(values) => runtime_values(&values),
                Err(error) => Outcome::Failed(interpreter_failure(&error)),
            }
        }
        CallShape::Curried => {
            let initialized = interpreter.call(function, &[]).unwrap();
            let RuntimeValue::Environment(first) = initialized[0] else {
                panic!("{} initializer did not return a closure", request.entry)
            };
            let mut environment = first;
            let mut produced = Vec::new();
            let mut outcome = None;
            for (stage, argument) in request.args.iter().copied().enumerate() {
                let RuntimeValue::Function(code) =
                    interpreter.heap.environments[environment].captures[0]
                else {
                    panic!("stage {stage} closure has no code")
                };
                let call = [
                    RuntimeValue::Environment(environment),
                    RuntimeValue::I64(argument),
                ];
                match interpreter.call(code, &call) {
                    Err(error) => {
                        outcome = Some(Outcome::Failed(interpreter_failure(&error)));
                        break;
                    }
                    Ok(values) if stage + 1 == request.args.len() => {
                        outcome = Some(runtime_values(&values));
                    }
                    Ok(values) => {
                        let RuntimeValue::Environment(next) = values[0] else {
                            panic!("stage {stage} did not return a closure")
                        };
                        produced.push(next);
                        environment = next;
                    }
                }
            }
            for environment in produced.into_iter().rev() {
                interpreter
                    .release_root(&RuntimeValue::Environment(environment))
                    .unwrap_or_else(|error| panic!("interpreter release: {error}"));
            }
            outcome.unwrap()
        }
    };
    match interpreter.finish() {
        Ok(summary) => println!(
            "  interpreter ownership: live heap objects {}, live root tokens {}, allocations {}, destructions {}",
            summary.live_heap_objects,
            summary.live_root_tokens,
            summary.total_allocations,
            summary.total_destructions,
        ),
        Err(error) => println!("  interpreter ownership: NOT FINISHED: {error}"),
    }
    (outcome, direct_entry)
}

fn print_state(boundary: &str, state: &NativeRuntimeState) {
    let mut counts = BTreeMap::<String, usize>::new();
    for event in &state.events {
        let name = format!("{event:?}");
        let name = name
            .split([' ', '{', '('])
            .next()
            .unwrap_or_default()
            .to_string();
        *counts.entry(name).or_default() += 1;
    }
    println!(
        "  native ownership [{boundary}]: live objects {}, live roots {}, recursion depth {}, cumulative events {:?}",
        state.live_objects, state.live_roots, state.current_recursion_depth, counts,
    );
}

fn run_test_route(request: &DemoRequest) -> Outcome {
    println!();
    println!(
        "[TEST-ONLY ROUTE] BackendRegressionPipeline (bypasses EffectAudit and UsageLinearity), acquisition {:?}, call {:?}, entry {:?}, arguments {:?}",
        request.acquisition, request.shape, request.entry, request.args,
    );
    let program = acquire(request, "BackendRegressionTestOnly");
    let main = (request.shape == CallShape::Main).then(|| {
        let mains: Vec<_> = program
            .module()
            .definitions
            .iter()
            .filter_map(|(id, data)| (data.name == request.entry).then_some(id))
            .collect();
        assert_eq!(
            mains.len(),
            1,
            "source must declare exactly one {}",
            request.entry
        );
        assert_eq!(
            program.module().definitions[mains[0]].user_parameter_count,
            0,
            "LOOM_DEMO_CALL=main needs a zero-parameter {}; use direct or curried",
            request.entry
        );
        mains[0]
    });
    let lowered = BackendRegressionPipeline::new(&session())
        .lower_to_lir(program)
        .unwrap_or_else(|error| {
            panic!(
                "test-only lowering stopped at {:?}: {error:?}",
                error.stage()
            )
        });
    let candidates: Vec<_> = lowered
        .lir()
        .functions
        .iter()
        .filter(|(_, function)| match main {
            Some(main) => function.source_def_id() == Some(main),
            None => {
                matches!(function.origin, FunctionOrigin::Source(_))
                    && function.abi_signature.params.is_empty()
                    && function.name == request.entry
            }
        })
        .map(|(id, _)| id)
        .collect();
    assert_eq!(
        candidates.len(),
        1,
        "exactly one LIR entry must correspond to {}",
        request.entry
    );
    let function = candidates[0];
    assert!(
        lowered.lir().functions[function]
            .abi_signature
            .params
            .is_empty()
    );

    let (interpreted, direct_entry) = interpret(lowered.lir(), request, function);
    println!("  interpreter (second engine): {interpreted}");

    let legalized = lowered
        .validate_lir()
        .unwrap_or_else(|error| panic!("LIR ownership validation: {error:?}"))
        .legalize()
        .unwrap_or_else(|error| panic!("storage legalization: {error:?}"));
    let native_entry = direct_entry.unwrap_or(function);
    let result_types: Vec<_> = legalized.backend_legal_lir().functions[native_entry]
        .physical_abi
        .host_results
        .components
        .iter()
        .map(|component| component.ty)
        .collect();
    let compilation = legalized
        .compile_jit()
        .unwrap_or_else(|error| panic!("native compilation: {error:?}"));
    let artifact = compilation.jit_artifact();
    let arguments: Vec<_> = request
        .args
        .iter()
        .copied()
        .map(NativeScalar::I64)
        .collect();
    let native = match request.shape {
        CallShape::Main | CallShape::Direct => {
            let outcome = if result_types.iter().all(|ty| *ty == LirType::I64) {
                let mut output = vec![NativeScalar::I64(SENTINEL); result_types.len()];
                let before = output.clone();
                let outcome = artifact
                    .invoke_into(native_entry, &arguments, &mut output)
                    .unwrap_or_else(|error| panic!("native invocation: {error:?}"));
                match outcome {
                    ExecutionOutcome::Trapped(_) => println!(
                        "  host output buffer unchanged after failure: {}",
                        output == before
                    ),
                    ExecutionOutcome::Returned(_) => {
                        println!("  host output buffer published: {output:?}")
                    }
                }
                outcome
            } else {
                artifact
                    .invoke(native_entry, &arguments)
                    .unwrap_or_else(|error| panic!("native invocation: {error:?}"))
            };
            print_state(
                "after the call; the host holds no closure handle",
                &artifact.runtime_state(),
            );
            native_values(outcome)
        }
        CallShape::Curried => {
            let mut handles: Vec<NativeClosureHandle> = Vec::new();
            let mut outcome = None;
            match artifact
                .create_closure(function, &[])
                .unwrap_or_else(|error| panic!("native closure creation: {error:?}"))
            {
                NativeClosureOutcome::Returned(handle) => handles.push(handle),
                NativeClosureOutcome::Trapped(code) => {
                    outcome = Some(Outcome::Failed(format!("{code:?}")))
                }
            }
            for (stage, argument) in arguments.iter().copied().enumerate() {
                if outcome.is_some() {
                    break;
                }
                let current = handles.last().unwrap();
                if stage + 1 == arguments.len() {
                    let result = current
                        .invoke(&[argument])
                        .unwrap_or_else(|error| panic!("native stage {stage}: {error:?}"));
                    outcome = Some(native_values(result));
                } else {
                    match current
                        .invoke_closure(&[argument])
                        .unwrap_or_else(|error| panic!("native stage {stage}: {error:?}"))
                    {
                        NativeClosureOutcome::Returned(handle) => handles.push(handle),
                        NativeClosureOutcome::Trapped(code) => {
                            outcome = Some(Outcome::Failed(format!("{code:?}")))
                        }
                    }
                }
            }
            print_state(
                &format!(
                    "after the call; the host still holds {} closure handle(s)",
                    handles.len()
                ),
                &artifact.runtime_state(),
            );
            while let Some(handle) = handles.pop() {
                drop(handle);
            }
            print_state(
                "after the host dropped every closure handle",
                &artifact.runtime_state(),
            );
            outcome.unwrap()
        }
    };
    println!(
        "  native audit verified for the invoked entry: {:?}",
        artifact.audit(native_entry).map(|audit| audit.verified)
    );
    println!("  native (Cranelift JIT): {native}");
    assert_eq!(
        interpreted, native,
        "the interpreter and native code disagree; do not present this result"
    );
    println!("  interpreter and native agree");
    native
}

fn run(request: &DemoRequest) {
    println!("{DISCLOSURE}");
    println!();
    println!(
        "Source {} ({} bytes):\n{}",
        request.source_path,
        request.text.len(),
        request.text.trim_end()
    );
    observe_production(request);
    let native = run_test_route(request);
    if let Some(expected) = &request.expect {
        assert_eq!(
            &native, expected,
            "the result differs from LOOM_DEMO_EXPECT (worked out by hand)"
        );
        println!("  matches the hand-worked expectation: {expected}");
    }
}

/// Image mode: one compilation on the same test-only route, then the
/// one-parameter entry is invoked natively for every pixel `p = x + width * y`
/// and the results are written as a binary PGM. The interpreter re-checks the
/// sample pixels named in `LOOM_DEMO_ARGS` (default `0`), and each sample must
/// agree with the native pixel.
struct ImageRequest {
    width: i64,
    height: i64,
    out: std::path::PathBuf,
    samples: Vec<i64>,
}

fn image_from_environment() -> Option<(DemoRequest, ImageRequest)> {
    let size = variable("LOOM_DEMO_IMAGE")?;
    let (width, height) = size
        .split_once('x')
        .unwrap_or_else(|| panic!("LOOM_DEMO_IMAGE must be WIDTHxHEIGHT, not {size:?}"));
    let (width, height) = (parse_i64(width), parse_i64(height));
    assert!(
        (1..=4096).contains(&width) && (1..=4096).contains(&height),
        "LOOM_DEMO_IMAGE dimensions must be between 1 and 4096"
    );
    let out = variable("LOOM_DEMO_IMAGE_OUT")
        .expect("LOOM_DEMO_IMAGE_OUT must name the .pgm file to write")
        .into();
    let mut request =
        request_from_environment().expect("image mode needs LOOM_DEMO_SOURCE as well");
    assert_eq!(
        request.shape,
        CallShape::Direct,
        "image mode needs LOOM_DEMO_CALL=direct and a one-parameter entry"
    );
    let samples = if request.args.is_empty() {
        vec![0]
    } else {
        std::mem::take(&mut request.args)
    };
    for p in &samples {
        assert!(
            (0..width * height).contains(p),
            "sample pixel {p} lies outside the {width}x{height} image"
        );
    }
    Some((
        request,
        ImageRequest {
            width,
            height,
            out,
            samples,
        },
    ))
}

fn run_image(request: &DemoRequest, image: &ImageRequest) {
    println!("{DISCLOSURE}");
    println!();
    println!(
        "Source {} ({} bytes):\n{}",
        request.source_path,
        request.text.len(),
        request.text.trim_end()
    );
    observe_production(request);
    println!();
    println!(
        "[TEST-ONLY ROUTE, IMAGE MODE] entry {:?}, {}x{} pixels, p = x + {} * y; native computes every pixel, the interpreter re-checks {} sample(s)",
        request.entry,
        image.width,
        image.height,
        image.width,
        image.samples.len(),
    );
    let program = acquire(request, "BackendRegressionTestOnlyImage");
    let lowered = BackendRegressionPipeline::new(&session())
        .lower_to_lir(program)
        .unwrap_or_else(|error| {
            panic!(
                "test-only lowering stopped at {:?}: {error:?}",
                error.stage()
            )
        });
    let candidates: Vec<_> = lowered
        .lir()
        .functions
        .iter()
        .filter(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
                && function.name == request.entry
        })
        .map(|(id, _)| id)
        .collect();
    assert_eq!(
        candidates.len(),
        1,
        "exactly one LIR entry must correspond to {}",
        request.entry
    );
    let function = candidates[0];

    let mut direct_entry = None;
    let mut sampled = Vec::new();
    for p in &image.samples {
        let sample = DemoRequest {
            source_path: request.source_path.clone(),
            text: request.text.clone(),
            shape: CallShape::Direct,
            entry: request.entry.clone(),
            args: vec![*p],
            expect: None,
            acquisition: request.acquisition,
        };
        let (outcome, entry) = interpret(lowered.lir(), &sample, function);
        direct_entry = entry;
        sampled.push((*p, outcome));
    }
    let native_entry = direct_entry.expect("the interpreter must discover the closure entry");

    let legalized = lowered
        .validate_lir()
        .unwrap_or_else(|error| panic!("LIR ownership validation: {error:?}"))
        .legalize()
        .unwrap_or_else(|error| panic!("storage legalization: {error:?}"));
    let result_types: Vec<_> = legalized.backend_legal_lir().functions[native_entry]
        .physical_abi
        .host_results
        .components
        .iter()
        .map(|component| component.ty)
        .collect();
    assert!(
        result_types.len() == 1 && result_types[0] == LirType::I64,
        "image mode needs an entry returning exactly one i64"
    );
    let compilation = legalized
        .compile_jit()
        .unwrap_or_else(|error| panic!("native compilation: {error:?}"));
    let artifact = compilation.jit_artifact();

    let mut pixels = Vec::with_capacity((image.width * image.height) as usize);
    let mut histogram = BTreeMap::<i64, usize>::new();
    for y in 0..image.height {
        for x in 0..image.width {
            let p = x + image.width * y;
            let arguments = vec![NativeScalar::I64(p)];
            let mut output = vec![NativeScalar::I64(SENTINEL)];
            match artifact
                .invoke_into(native_entry, &arguments, &mut output)
                .unwrap_or_else(|error| panic!("native invocation at p={p}: {error:?}"))
            {
                ExecutionOutcome::Returned(_) => {}
                ExecutionOutcome::Trapped(code) => {
                    panic!("pixel p={p} trapped with {code:?}; stop the demo")
                }
            }
            let value = match &output[0] {
                NativeScalar::I64(value) => *value,
                other => panic!("pixel p={p} returned {other:?}, not an i64"),
            };
            assert!(
                (0..=255).contains(&value),
                "pixel p={p} returned {value}, outside 0..=255"
            );
            *histogram.entry(value).or_default() += 1;
            pixels.push(value as u8);
        }
    }
    for (p, interpreted) in &sampled {
        let native = Outcome::Returned(vec![pixels[*p as usize].to_string()]);
        println!(
            "  sample p={p} (x={}, y={}): interpreter {interpreted}, native {native}",
            p % image.width,
            p / image.width
        );
        assert_eq!(
            interpreted, &native,
            "the interpreter and native code disagree at p={p}; do not present this image"
        );
    }
    print_state(
        "after every pixel; the host holds no closure handle",
        &artifact.runtime_state(),
    );
    let mut file = format!("P5\n{} {}\n255\n", image.width, image.height).into_bytes();
    file.extend_from_slice(&pixels);
    std::fs::write(&image.out, &file)
        .unwrap_or_else(|error| panic!("cannot write {:?}: {error}", image.out));
    println!(
        "  wrote {} ({} pixels); value histogram {:?}",
        image.out.display(),
        pixels.len(),
        histogram
    );
}

#[test]
#[ignore = "owner live demo image mode on the private test-only backend route; set LOOM_DEMO_SOURCE, LOOM_DEMO_CALL=direct, LOOM_DEMO_ENTRY, LOOM_DEMO_IMAGE and LOOM_DEMO_IMAGE_OUT, then run explicitly"]
fn demo_test_only_route_image_from_environment() {
    let Some((request, image)) = image_from_environment() else {
        println!("LOOM_DEMO_IMAGE is not set; the image demo did nothing.");
        return;
    };
    std::thread::Builder::new()
        .name("loom_demo_image".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || run_image(&request, &image))
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[ignore = "owner live demo on the private test-only backend route; set LOOM_DEMO_SOURCE and run explicitly"]
fn demo_test_only_route_from_environment() {
    let Some(request) = request_from_environment() else {
        println!("LOOM_DEMO_SOURCE is not set; the demo runner did nothing.");
        return;
    };
    std::thread::Builder::new()
        .name("loom_demo_runner".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || run(&request))
        .unwrap()
        .join()
        .unwrap();
}
