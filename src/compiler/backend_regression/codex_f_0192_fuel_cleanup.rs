// PROPOSED: Codex F 0192 own ordinary interpreter fuel cleanup regressions.
// SOURCE: shared route adapted from the hash-bound J 0034 harness.
use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
use crate::compiler::linker::Linker;
use crate::compiler::pipeline::ValidatedCompilation;
use crate::compiler::pipeline::{BackendRegressionPipeline, CompilationSession};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::ids::LirFunctionId;
use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
use crate::lir::module::LirModule;
use crate::parser::lexer::Lexer;
use crate::parser::parser::Parser;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::path::Path;
use std::time::Instant;

fn emit(stage: &str, status: &str, data: serde_json::Value) {
    println!(
        "SOURCE_RECORD {}",
        serde_json::json!({"claim":"SOURCE", "stage":stage, "status":status, "data":data})
    );
}

fn need<T, E: std::fmt::Debug>(stage: &str, value: Result<T, E>) -> T {
    match value {
        Ok(value) => value,
        Err(error) => {
            emit(
                stage,
                "FAIL",
                serde_json::json!({"error":format!("{error:?}")}),
            );
            panic!("first failure in {stage}: {error:?}");
        }
    }
}

fn require(stage: &str, condition: bool, detail: &str) {
    if !condition {
        emit(stage, "FAIL", serde_json::json!({"error":detail}));
        panic!("first failure in {stage}: {detail}");
    }
}

fn prepare(
    source: &str,
    fixture: &str,
    program_sha256: &str,
) -> (ValidatedCompilation, LirFunctionId) {
    emit(
        "disclosure",
        "TEST_ONLY",
        serde_json::json!({
            "route":"cfg(test) BackendRegressionPipeline",
            "bypasses":["production EffectAudit","UsageLinearity"],
            "optimizer_enabled":false, "production_conformance":false,
            "program_sha256":program_sha256, "fixture":fixture,
            "engine_resource_stop_reproduction":true
        }),
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/compiler/backend_regression/fixtures")
        .join(fixture);
    let disk = need("source_identity", std::fs::read(&path));
    require(
        "source_identity",
        disk == source.as_bytes(),
        "disk source differs from compiled fixture",
    );

    emit("parse", "START", serde_json::json!({}));
    let started = Instant::now();
    let tokens = need("parse", Lexer::lex(source));
    let mut parser = Parser::new_with_file(tokens, path.clone());
    let parsed = need("parse", parser.parse_to_pcg_instance());
    drop(parsed);
    emit(
        "parse",
        "PASS",
        serde_json::json!({"wall_ns":started.elapsed().as_nanos()}),
    );

    emit("front_end", "START", serde_json::json!({}));
    let started = Instant::now();
    let context = need(
        "front_end",
        SourceCompilationIdentityContextV1::new(
            vec!["CodexF0192".into()],
            vec!["L5ResourceStops".into()],
            Vec::new(),
        ),
    );
    let program = need(
        "front_end",
        Linker::new().link_unclassified_with_source_identity(
            path.to_str().expect("fixture path must be Unicode"),
            context.clone(),
        ),
    );
    require(
        "front_end",
        program.module().source_identity_context.as_ref() == Some(&context),
        "source identity context changed",
    );
    need(
        "front_end",
        independently_validate_module_source_authority(program.module()),
    );
    // Test-fixture entry selection only. Lowered functions are joined by
    // this exact DefId, never rediscovered by their display names.
    let mains: Vec<_> = program
        .module()
        .definitions
        .iter()
        .filter_map(|(id, definition)| (definition.name == "main").then_some(id))
        .collect();
    require(
        "front_end",
        mains.len() == 1,
        "fixture must have one main declaration",
    );
    let main = mains[0];
    emit(
        "source_definitions",
        "FROZEN",
        serde_json::json!({"definitions":program.module().definitions.iter().map(|(id,d)|serde_json::json!({"id":format!("{id:?}"),"name":d.name,"user_parameters":d.user_parameter_count})).collect::<Vec<_>>() }),
    );
    require(
        "front_end",
        program.module().definitions[main].user_parameter_count == 1,
        "main must take exactly one parameter",
    );
    emit(
        "front_end",
        "PASS",
        serde_json::json!({"wall_ns":started.elapsed().as_nanos(), "main_def":format!("{main:?}")}),
    );

    emit("lowering", "START", serde_json::json!({}));
    let started = Instant::now();
    let session = CompilationSession::new(
        SelectedTarget::bootstrap_host(),
        CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    );
    let lowered = match BackendRegressionPipeline::new(&session).lower_to_lir(program) {
        Ok(value) => value,
        Err(error) => {
            emit(
                "lowering",
                "FAIL",
                serde_json::json!({
                    "pipeline_substage":format!("{:?}",error.stage()), "error":format!("{error:?}")
                }),
            );
            panic!("first pipeline failure at {:?}: {error:?}", error.stage());
        }
    };
    let entries: Vec<_> = lowered
        .lir()
        .functions
        .iter()
        .filter_map(|(id, f)| {
            (f.source_def_id() == Some(main) && f.abi_signature.params.is_empty()).then_some(id)
        })
        .collect();
    require(
        "lowering",
        entries.len() == 1,
        "exact source DefId must yield one zero-argument initializer",
    );
    let initializer = entries[0];
    emit(
        "lowering",
        "PASS",
        serde_json::json!({
            "wall_ns":started.elapsed().as_nanos(), "lir_functions":lowered.lir().functions.len(),
            "initializer":format!("{initializer:?}")
        }),
    );

    emit("lir_validation", "START", serde_json::json!({}));
    let started = Instant::now();
    let validated = need("lir_validation", lowered.validate_lir());
    emit(
        "lir_validation",
        "PASS",
        serde_json::json!({"wall_ns":started.elapsed().as_nanos()}),
    );
    freeze_lir(validated.lir());
    (validated, initializer)
}

fn freeze_lir(module: &LirModule) {
    let report = need(
        "ownership_freeze",
        crate::lir::validator::LirValidator::validate_with_report(module),
    );
    let functions = module
        .functions
        .iter()
        .map(|(id, f)| {
            let blocks = f.blocks.iter().map(|(bid, b)| serde_json::json!({
            "block":format!("{bid:?}"), "parameters":format!("{:?}",b.params),
            "instructions":b.instructions.iter().map(|iid|serde_json::json!({
                "id":format!("{iid:?}"), "operation":format!("{:?}",f.instructions[*iid].operation),
                "results":format!("{:?}",f.instructions[*iid].results)
            })).collect::<Vec<_>>(),
            "terminator":b.terminator.as_ref().map(|t|format!("{:?}",t.operation))
        })).collect::<Vec<_>>();
            serde_json::json!({"id":format!("{id:?}"),"origin":format!("{:?}",f.origin),
            "source_def":format!("{:?}",f.source_def_id()),"name_for_display_only":f.name,
            "abi":format!("{:?}",f.abi_signature),"blocks":blocks,
            "pre_execution_rows":report.function(id).map(|r|r.pre_execution_sites().iter().map(|row|serde_json::json!({"site":format!("{:?}",row.site),"actions":format!("{:?}",row.actions),"action_count":row.actions.len()})).collect::<Vec<_>>()),
            "ownership_rows":format!("{:#?}",report.function(id))})
        })
        .collect::<Vec<_>>();
    let plans = module.closure_planning.plans.iter().map(|(id,p)|serde_json::json!({
        "plan":format!("{id:?}"),"site":format!("{:?}",p.site),"owner":format!("{:?}",p.owner),
        "helper":format!("{:?}",p.helper),"storage":format!("{:?}",p.storage),
        "layout":format!("{:?}",p.layout),"capture_count":p.captures.len()
    })).collect::<Vec<_>>();
    emit(
        "lir_freeze",
        "FROZEN",
        serde_json::json!({"functions":functions,"closure_plans":plans,"row_struct_bytes":std::mem::size_of::<crate::lir::ownership_validator::ValidatedPreExecutionCleanupSite>(),"action_bytes":std::mem::size_of::<crate::lir::provenance::CleanupAction>()}),
    );
}

const FACTORY: &str = include_str!("fixtures/fuel_stop_minimal_factory.loom");
const SCALAR: &str = include_str!("fixtures/fuel_stop_scalar_completion.loom");
const FACTORY_HASH: &str = "c293388a7ffaddda812a01bf0645489709f94b239a6854838812c6480efe8a9c";
const SCALAR_HASH: &str = "c49f239b90f2a22f8e386f4c7b23d68e1d6729a7d21a063849f885899b560724";

fn state(i: &Interpreter<'_>) -> serde_json::Value {
    let s = i.ownership_summary();
    let (steps, frames, depth, ..) = i.p0_s1_entry_state_for_test();
    serde_json::json!({"steps":steps,"frames":frames,"depth":depth,
        "live_objects":s.live_heap_objects,"live_roots":s.live_root_tokens,
        "allocations":s.total_allocations,"destructions":s.total_destructions,
        "events":format!("{:?}", i.ownership_events)})
}

fn closed(i: &Interpreter<'_>) {
    let s = i.ownership_summary();
    assert_eq!(s.live_heap_objects, 0, "live objects: {:?}", state(i));
    assert_eq!(s.live_root_tokens, 0, "live roots: {:?}", state(i));
    assert_eq!(s.total_allocations, s.total_destructions);
    assert_eq!(i.p0_s1_entry_state_for_test().2, 0);
    i.finish().expect("all logical ownership must close");
    emit("closed", "PASS", state(i));
}

fn main_body(
    i: &mut Interpreter<'_>,
    init: LirFunctionId,
) -> (crate::lir::interpreter::EnvironmentHandle, LirFunctionId) {
    let initialized = i.call(init, &[]).expect("initializer");
    assert_eq!(initialized.len(), 1);
    let RuntimeValue::Environment(env) = initialized[0] else {
        panic!("expected main closure")
    };
    let RuntimeValue::Function(entry) = i.heap.environments[env].captures[0] else {
        panic!("expected main code")
    };
    assert_eq!(i.p0_s1_entry_state_for_test().0, 3);
    assert!(!i.is_live_root(&initialized[0]), "initializer is static");
    (env, entry)
}

fn stopped(source: &str, fixture: &str, hash: &str, fuel: u64, allocations: Option<usize>) {
    let (validated, init) = prepare(source, fixture, hash);
    let mut i = Interpreter::validate_with_limits(
        validated.lir(),
        InterpreterLimits {
            max_steps: fuel,
            max_call_depth: 64,
        },
    )
    .expect("admit");
    let result = if fuel < 3 {
        i.call(init, &[])
    } else {
        let (env, entry) = main_body(&mut i, init);
        i.call(
            entry,
            &[RuntimeValue::Environment(env), RuntimeValue::I64(0)],
        )
    };
    let error = result.expect_err("fuel must stop before completion");
    emit(
        "fuel_stop",
        "OBSERVED",
        serde_json::json!({"fuel":fuel,"error":error,"state":state(&i)}),
    );
    assert_eq!(
        error,
        format!("InterpreterStepLimit: maximum step count {fuel} exceeded")
    );
    assert_eq!(
        i.p0_s1_entry_state_for_test().0,
        fuel,
        "cleanup consumes no source steps"
    );
    if let Some(count) = allocations {
        assert_eq!(i.ownership_summary().total_allocations, count);
    }
    // No result exists and no orphan is adopted or manually released here.
    closed(&i);
}

#[test]
fn l5_01_factory_terminator_fuel_cleanup() {
    stopped(
        FACTORY,
        "fuel_stop_minimal_factory.loom",
        FACTORY_HASH,
        6,
        Some(1),
    );
}

#[test]
fn l5_01_scalar_instruction_fuel_cleanup() {
    // Steps 15..17 construct make_adder's closure; step 18 returns it.
    // Step 19 is the caller's LoadCapture inst5, before any new handoff.
    stopped(
        SCALAR,
        "fuel_stop_scalar_completion.loom",
        SCALAR_HASH,
        18,
        Some(1),
    );
}

#[test]
fn l5_01_factory_before_acquisition_unchanged() {
    stopped(
        FACTORY,
        "fuel_stop_minimal_factory.loom",
        FACTORY_HASH,
        3,
        Some(0),
    );
}

#[test]
fn l5_01_factory_normal_return_unchanged() {
    let (validated, init) = prepare(FACTORY, "fuel_stop_minimal_factory.loom", FACTORY_HASH);
    let mut i = Interpreter::validate_with_limits(
        validated.lir(),
        InterpreterLimits {
            max_steps: 7,
            max_call_depth: 64,
        },
    )
    .unwrap();
    let (env, entry) = main_body(&mut i, init);
    let result = i
        .call(
            entry,
            &[RuntimeValue::Environment(env), RuntimeValue::I64(0)],
        )
        .expect("factory returns");
    assert_eq!(result.len(), 1);
    assert!(i.is_live_root(&result[0]));
    assert_eq!(i.ownership_summary().live_heap_objects, 1);
    assert_eq!(i.ownership_summary().live_root_tokens, 1);
    assert_eq!(i.ownership_summary().total_allocations, 1);
    assert_eq!(i.p0_s1_entry_state_for_test().0, 7);
    emit("normal_return", "OBSERVED", state(&i));
    i.release_root(&result[0])
        .expect("lawful returned root release");
    closed(&i);
}

#[test]
fn l5_01_scalar_normal_return_unchanged() {
    let (validated, init) = prepare(SCALAR, "fuel_stop_scalar_completion.loom", SCALAR_HASH);
    let mut i = Interpreter::validate_with_limits(
        validated.lir(),
        InterpreterLimits {
            max_steps: 39,
            max_call_depth: 64,
        },
    )
    .unwrap();
    let (env, entry) = main_body(&mut i, init);
    let result = i
        .call(
            entry,
            &[RuntimeValue::Environment(env), RuntimeValue::I64(0)],
        )
        .expect("scalar returns");
    assert_eq!(result.as_slice(), &[RuntimeValue::I64(3)]);
    assert_eq!(i.p0_s1_entry_state_for_test().0, 39);
    assert_eq!(i.ownership_summary().total_allocations, 2);
    emit("normal_return", "OBSERVED", state(&i));
    closed(&i);
}

#[test]
fn l5_01_scalar_every_fuel_boundary_cleanup() {
    for fuel in 1..39 {
        stopped(
            SCALAR,
            "fuel_stop_scalar_completion.loom",
            SCALAR_HASH,
            fuel,
            None,
        );
    }
}

#[test]
fn l5_01_fuel_cleanup_preserves_borrowed_host_root() {
    let (validated, init) = prepare(FACTORY, "fuel_stop_minimal_factory.loom", FACTORY_HASH);
    let mut i = Interpreter::validate_with_limits(
        validated.lir(),
        InterpreterLimits {
            max_steps: 7,
            max_call_depth: 64,
        },
    )
    .unwrap();
    let (env, entry) = main_body(&mut i, init);
    let result = i
        .call(
            entry,
            &[RuntimeValue::Environment(env), RuntimeValue::I64(0)],
        )
        .unwrap();
    let RuntimeValue::Environment(inner) = result[0] else {
        panic!("expected inner closure")
    };
    let RuntimeValue::Function(code) = i.heap.environments[inner].captures[0] else {
        panic!("expected code")
    };
    let error = i
        .call(
            code,
            &[RuntimeValue::Environment(inner), RuntimeValue::I64(3)],
        )
        .expect_err("no fuel remains");
    assert_eq!(error, "InterpreterStepLimit: maximum step count 7 exceeded");
    assert!(i.is_live_root(&result[0]));
    assert_eq!(i.ownership_summary().live_heap_objects, 1);
    assert_eq!(i.ownership_summary().live_root_tokens, 1);
    assert_eq!(i.heap.environments[inner].strong_count, 1);
    assert_eq!(i.ownership_summary().total_destructions, 0);
    emit("borrowed_root_preserved", "OBSERVED", state(&i));
    i.release_root(&result[0]).unwrap();
    closed(&i);
}

mod codex_f_0193_trampolines;
