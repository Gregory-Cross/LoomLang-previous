use Loom::compiler::linker::Linker;
use Loom::lir::printer::LirPrinter;
use Loom::lir::validator::LirValidator;
use std::fs;
use std::io::Write;
use std::path::Path;

use Loom::compiler::categorical_egraph::{
    CategoricalEGraphConfig, EGraphOptimizationDisposition, optimize_categorical_module_for_target,
};
use Loom::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use Loom::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::lir::interpreter::{EnvironmentHandle, Interpreter, OwnershipEvent, RuntimeValue};
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::pcg::ids::StructureId;
use Loom::pcg::module::DefinitionKind;
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

pub struct TestStructureFixture {
    pub graph: StructureGraph,
    pub unit: StructureId,
    pub machine_i64: StructureId,
    pub closure: StructureId,
    pub closure_and_i64: StructureId,
    pub closure_and_two_i64: StructureId,
    pub closure_and_closure: StructureId,
    pub pair_i64_i64: StructureId,
    pub tuple_i64_i64_i64: StructureId,
}

fn replace_golden(path: &Path, contents: &str) {
    let temporary = path.with_extension(format!("lir.tmp.{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary)
        .unwrap_or_else(|error| panic!("failed to create {}: {error}", temporary.display()));
    file.write_all(contents.as_bytes())
        .unwrap_or_else(|error| panic!("failed to write {}: {error}", temporary.display()));
    file.sync_all()
        .unwrap_or_else(|error| panic!("failed to flush {}: {error}", temporary.display()));
    drop(file);

    atomic_replace(&temporary, path)
        .unwrap_or_else(|error| panic!("failed to install {}: {error}", path.display()));
}

#[cfg(not(windows))]
fn atomic_replace(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn atomic_replace(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    unsafe extern "system" {
        fn MoveFileExW(
            existing_file_name: *const u16,
            new_file_name: *const u16,
            flags: u32,
        ) -> i32;
    }

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    let source: Vec<u16> = temporary
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let target: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        MoveFileExW(
            source.as_ptr(),
            target.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if result == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn check_or_update_golden(path: &Path, actual: &str, update: bool) -> Result<(), String> {
    if update {
        replace_golden(path, actual);
        return Ok(());
    }

    let expected = fs::read_to_string(path).unwrap_or_default();
    let normalized_actual = actual.replace("\r\n", "\n");
    let normalized_expected = expected.replace("\r\n", "\n");
    if normalized_actual.trim() == normalized_expected.trim() {
        Ok(())
    } else {
        Err(format!(
            "Mismatch in {}:\nExpected:\n{}\nActual:\n{}",
            path.display(),
            expected,
            actual
        ))
    }
}

fn call_unary_closure(
    interpreter: &mut Interpreter<'_>,
    environment: EnvironmentHandle,
    argument: i64,
) -> Vec<RuntimeValue> {
    let function = match interpreter.heap.environments[environment].captures[0] {
        RuntimeValue::Function(function) => function,
        ref value => panic!("closure environment has no code reference: {value:?}"),
    };
    interpreter
        .call(
            function,
            &[
                RuntimeValue::Environment(environment),
                RuntimeValue::I64(argument),
            ],
        )
        .expect("closure call failed")
        .into_vec()
}

impl TestStructureFixture {
    pub fn new() -> Self {
        let mut graph = StructureGraph::new();
        let unit = graph.nodes.push(ConcreteStructure::Unit);
        let machine_i64 = graph.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            crate::structure_graph::MachineScalar::MachineI64,
        );
        let closure = graph.nodes.push(ConcreteStructure::Closure);
        let closure_and_i64 = graph.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, machine_i64],
        });
        let closure_and_closure = graph.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, closure],
        });
        let pair_i64_i64 = graph.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![machine_i64, machine_i64],
        });
        let tuple_i64_i64_i64 = graph.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![machine_i64, machine_i64, machine_i64],
        });
        let closure_and_two_i64 = graph.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, machine_i64, machine_i64],
        });

        Self {
            graph,
            unit,
            machine_i64,
            closure,
            closure_and_i64,
            closure_and_two_i64,
            closure_and_closure,
            pair_i64_i64,
            tuple_i64_i64_i64,
        }
    }
}

fn assert_lir_golden(case: &str) {
    let loom_file = format!("tests/fixtures/lir/{}.loom", case);
    let lir_file = format!("tests/fixtures/lir/{}.lir", case);

    let initial = Linker::new()
        .link_unclassified(&loom_file)
        .unwrap_or_else(|e| panic!("Failed to elaborate {case}: {e:?}"));
    let mut module = initial.module().clone();
    let fixture = TestStructureFixture::new();

    // Golden fixtures deliberately instantiate pre-monomorphic source programs
    // at the earliest public MonoCat boundary. This keeps the suite focused on
    // concrete classification and LIR while still crossing every sealed P2A
    // transition.
    let definition_ids = module.definitions.keys().collect::<Vec<_>>();
    for definition_id in definition_ids {
        let definition = &module.definitions[definition_id];
        let iterate_state_source = match module.graph.get_node(definition.root) {
            Some(MonoCatNode::CatIterate { .. }) => match case {
                "iterate_countdown" => Some(fixture.closure_and_i64),
                "iterate_factorial" | "iterate_gcd" => Some(fixture.closure_and_two_i64),
                _ => None,
            },
            _ => None,
        };
        let returns_closure = matches!(
            module.graph.get_node(definition.root),
            Some(MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. })
        );
        let accepts_callable = match module.graph.get_node(definition.root) {
            Some(MonoCatNode::CatCurry { func, .. }) => {
                match module.graph.get_node(module.definitions[*func].root) {
                    Some(MonoCatNode::CatEval { closure, .. }) => !matches!(
                        module.graph.get_node(*closure),
                        Some(MonoCatNode::CatConstant(_))
                    ),
                    _ => false,
                }
            }
            _ => false,
        };
        let signature = ConcreteMorphismSignature {
            source: iterate_state_source.unwrap_or_else(|| match definition.kind {
                DefinitionKind::GlobalInitializer => fixture.unit,
                DefinitionKind::Closure if accepts_callable => fixture.closure_and_closure,
                DefinitionKind::Closure => fixture.closure_and_i64,
                DefinitionKind::Function => match definition.user_parameter_count {
                    0 => fixture.unit,
                    1 => fixture.machine_i64,
                    2 => fixture.pair_i64_i64,
                    3 => fixture.tuple_i64_i64_i64,
                    count => panic!("unsupported fixture function arity {count}"),
                },
            }),
            target: if returns_closure {
                fixture.closure
            } else {
                fixture.machine_i64
            },
        };
        module.definitions[definition_id].signature = Some(signature);
    }

    let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, fixture.graph);
    let evidence_erased = EvidenceErasedMonoCatProgram::validate(monomorphized)
        .unwrap_or_else(|error| panic!("Evidence boundary failed for {case}: {error:?}"));
    let semantically_typed = Loom::compiler::semantic_signature::derive(evidence_erased)
        .unwrap_or_else(|error| panic!("Signature derivation failed for {case}: {error:?}"));
    let callable_materialized =
        Loom::compiler::callable_materialization::CallableMaterialization::run(semantically_typed)
            .unwrap_or_else(|error| {
                panic!("Callable materialization failed for {case}: {error:?}")
            });
    let optimized = optimize_categorical_module_for_target(
        callable_materialized,
        Loom::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &CategoricalEGraphConfig {
            enabled: false,
            ..CategoricalEGraphConfig::default()
        },
    )
    .unwrap_or_else(|error| panic!("Optimization boundary failed for {case}: {error:?}"));
    assert_eq!(
        optimized.optimization_reports().disposition(),
        EGraphOptimizationDisposition::DisabledPassThrough
    );
    let signed = TargetSignedMonoCatProgram::validate(optimized)
        .unwrap_or_else(|error| panic!("Signing failed for {case}: {error:?}"));
    let lowerable = RepresentationClassifier::classify(signed)
        .unwrap_or_else(|error| panic!("Classification failed for {case}: {error:?}"));
    let module = SSALowerer::lower(lowerable)
        .unwrap_or_else(|error| panic!("Lowering failed for {case}: {error:?}"));

    let textual_lir = LirPrinter::print(&module);
    let repeated_textual_lir = LirPrinter::print(&module);
    assert_eq!(
        textual_lir, repeated_textual_lir,
        "LIR printer output is nondeterministic for {case}"
    );

    LirValidator::validate(&module).unwrap_or_else(|e| {
        panic!(
            "Validation failed for {}: {:?}\nGenerated LIR:\n{}",
            case, e, textual_lir
        )
    });

    // Evaluate via interpreter
    let mut interpreter = Interpreter::validate(&module).unwrap();

    // Find the 'main' function if it exists, otherwise default to function 0
    let entry_func = module
        .functions
        .iter()
        .find(|(_, f)| f.name == "main")
        .map(|(id, _)| id)
        .unwrap_or(Loom::lir::ids::LirFunctionId::from_u32(0));

    let expected_eval = match case {
        "identity" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(5)])),
        "double_plus_one" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(11)])),
        "compose_order" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(13)])),
        "fanout_mul" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(25)])),
        "fst_projection" => Some((
            vec![RuntimeValue::I64(5), RuntimeValue::I64(10)],
            vec![RuntimeValue::I64(5)],
        )),
        "snd_projection" => Some((
            vec![RuntimeValue::I64(5), RuntimeValue::I64(10)],
            vec![RuntimeValue::I64(10)],
        )),
        "constant" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(42)])),
        "forward_call" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(7)])),
        "lambda_01_id" => Some((vec![RuntimeValue::I64(8)], vec![RuntimeValue::I64(8)])),
        "lambda_02_fst" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(8)],
        )),
        "lambda_03_snd" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(9)],
        )),
        "lambda_04_mid" => Some((
            vec![
                RuntimeValue::I64(8),
                RuntimeValue::I64(9),
                RuntimeValue::I64(10),
            ],
            vec![RuntimeValue::I64(9)],
        )),
        "lambda_05_reorder" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(72)],
        )),
        "lambda_06_dup" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(64)],
        )),
        "lambda_07_nested" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(17)],
        )),
        "lambda_08_shadow" => Some((
            vec![RuntimeValue::I64(8), RuntimeValue::I64(9)],
            vec![RuntimeValue::I64(9)],
        )),
        "make_adder" => Some((
            vec![RuntimeValue::I64(5), RuntimeValue::I64(3)],
            vec![RuntimeValue::I64(8)],
        )),
        "lambda_09_mixed" => Some((
            vec![
                RuntimeValue::I64(8),
                RuntimeValue::I64(2),
                RuntimeValue::I64(3),
            ],
            vec![RuntimeValue::I64(14)],
        )),
        "sum_case" => Some((vec![], vec![RuntimeValue::I64(10)])),
        "iterate_countdown" => Some((vec![RuntimeValue::I64(5)], vec![RuntimeValue::I64(0)])),
        "iterate_factorial" => Some((
            vec![RuntimeValue::I64(5), RuntimeValue::I64(1)],
            vec![RuntimeValue::I64(120)],
        )),
        "iterate_gcd" => Some((
            vec![RuntimeValue::I64(48), RuntimeValue::I64(18)],
            vec![RuntimeValue::I64(6)],
        )),
        _ => None,
    };

    if let Some((args, expected_result)) = expected_eval {
        let entry_arity = module.functions[entry_func].abi_signature.params.len();
        let mut pending_args = args;
        let mut actual = if entry_arity == pending_args.len() {
            let result = interpreter
                .call(entry_func, &pending_args)
                .expect("Interpreter failed to evaluate direct entry function");
            pending_args.clear();
            result
        } else {
            interpreter
                .call(entry_func, &[])
                .expect("Interpreter failed to evaluate main")
        };

        // Continuously evaluate closures with arguments
        let mut pending_args = pending_args.into_iter();
        while let Some(arg) = pending_args.next() {
            if actual.len() == 1 {
                if let RuntimeValue::Environment(env_id) = actual[0] {
                    let env = interpreter.heap.environments.get(env_id).unwrap();
                    let func_val = &env.captures[0];
                    if let RuntimeValue::Function(func_id) = func_val {
                        let callee_root = RuntimeValue::Environment(env_id);
                        let mut closure_args = smallvec::SmallVec::<[RuntimeValue; 4]>::new();
                        closure_args.push(RuntimeValue::Environment(env_id));
                        closure_args.push(arg);
                        let additional = module.functions[*func_id]
                            .abi_signature
                            .params
                            .len()
                            .saturating_sub(2);
                        for _ in 0..additional {
                            closure_args.push(
                                pending_args
                                    .next()
                                    .expect("closure expected another user argument"),
                            );
                        }
                        actual = interpreter
                            .call(*func_id, &closure_args)
                            .expect("Interpreter failed to evaluate closure");
                        if interpreter.is_live_root(&callee_root) {
                            interpreter.release_root(&callee_root).unwrap();
                        }
                        continue;
                    }
                }
            }
            panic!("Expected closure but got {:?}", actual);
        }

        assert_eq!(
            actual.into_vec(),
            expected_result,
            "Interpreter execution mismatch for {}",
            case
        );

        if case == "make_adder" {
            assert!(
                interpreter.ownership_events.iter().any(|event| matches!(
                    event,
                    OwnershipEvent::HeapEnvironmentAllocated { site, .. }
                        if module.closure_planning.plans.iter().any(|(_, plan)|
                            plan.site == *site
                                && plan.storage
                                    == Loom::compiler::closure_plan::EnvironmentStorageClass::RcHeap)
                )),
                "make_adder must allocate its escaping captured closure on the abstract RC heap"
            );

            let initializer = module
                .functions
                .iter()
                .find(|(_, function)| function.name == "make_adder")
                .map(|(id, _)| id)
                .expect("make_adder initializer");
            let outer = interpreter.call(initializer, &[]).unwrap();
            let RuntimeValue::Environment(outer_environment) = outer[0] else {
                panic!("make_adder initializer did not return a closure")
            };
            let first = call_unary_closure(&mut interpreter, outer_environment, 2);
            let second = call_unary_closure(&mut interpreter, outer_environment, 7);
            let RuntimeValue::Environment(first_environment) = first[0] else {
                panic!("make_adder(2) did not return a closure")
            };
            let RuntimeValue::Environment(second_environment) = second[0] else {
                panic!("make_adder(7) did not return a closure")
            };
            assert_ne!(first_environment, second_environment);
            assert_eq!(
                call_unary_closure(&mut interpreter, first_environment, 10),
                [RuntimeValue::I64(12)]
            );
            assert_eq!(
                call_unary_closure(&mut interpreter, first_environment, 20),
                [RuntimeValue::I64(22)]
            );
            assert_eq!(
                call_unary_closure(&mut interpreter, second_environment, 10),
                [RuntimeValue::I64(17)]
            );
            interpreter.release_root(&first[0]).unwrap();
            interpreter.release_root(&second[0]).unwrap();
        }

        interpreter.finish().unwrap();
    }

    // Install an accepted snapshot only after validation, deterministic
    // printing, and executable semantic checks have completed.
    check_or_update_golden(
        Path::new(&lir_file),
        &textual_lir,
        std::env::var_os("UPDATE_GOLDENS").is_some(),
    )
    .unwrap_or_else(|message| panic!("Golden file mismatch for {case}:\n{message}"));
}

#[test]
fn golden_mismatch_fails_without_rewriting_fixture() {
    let path =
        std::env::temp_dir().join(format!("loom_read_only_golden_{}.lir", std::process::id()));
    fs::write(&path, "expected fixture\n").unwrap();

    let result = check_or_update_golden(&path, "regressed output\n", false);
    assert!(
        result.is_err(),
        "a mismatch must fail in ordinary test mode"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "expected fixture\n");

    let _ = fs::remove_file(path);
}

#[test]
fn golden_comparison_is_independent_of_platform_line_endings() {
    let path = std::env::temp_dir().join(format!(
        "loom_line_ending_golden_{}.lir",
        std::process::id()
    ));
    fs::write(&path, "line one\r\nline two\r\n").unwrap();

    let result = check_or_update_golden(&path, "line one\nline two\n", false);
    assert!(result.is_ok());
    assert_eq!(
        fs::read(&path).unwrap(),
        b"line one\r\nline two\r\n",
        "comparison must not rewrite the checked-in snapshot"
    );

    let _ = fs::remove_file(path);
}

#[test]
fn test_identity() {
    assert_lir_golden("identity");
}

#[test]
fn test_double_plus_one() {
    assert_lir_golden("double_plus_one");
}

#[test]
fn test_compose_order() {
    assert_lir_golden("compose_order");
}

#[test]
fn test_fanout_mul() {
    assert_lir_golden("fanout_mul");
}

#[test]
fn test_fst_projection() {
    assert_lir_golden("fst_projection");
}

#[test]
fn test_snd_projection() {
    assert_lir_golden("snd_projection");
}

#[test]
fn test_constant() {
    assert_lir_golden("constant");
}

#[test]
fn test_forward_call() {
    assert_lir_golden("forward_call");
}

#[test]
fn test_lambda_01_id() {
    assert_lir_golden("lambda_01_id");
}

#[test]
fn test_lambda_02_fst() {
    assert_lir_golden("lambda_02_fst");
}

#[test]
fn test_lambda_03_snd() {
    assert_lir_golden("lambda_03_snd");
}

#[test]
fn test_lambda_04_mid() {
    assert_lir_golden("lambda_04_mid");
}

#[test]
fn test_lambda_05_reorder() {
    assert_lir_golden("lambda_05_reorder");
}

#[test]
fn test_lambda_06_dup() {
    assert_lir_golden("lambda_06_dup");
}

#[test]
fn test_lambda_07_nested() {
    assert_lir_golden("lambda_07_nested");
}

#[test]
fn test_lambda_08_shadow() {
    assert_lir_golden("lambda_08_shadow");
}

#[test]
fn test_lambda_09_mixed() {
    assert_lir_golden("lambda_09_mixed");
}

#[test]
fn test_sum_case() {
    assert_lir_golden("sum_case");
}

#[test]
fn test_iterate_countdown() {
    assert_lir_golden("iterate_countdown");
}

#[test]
#[ignore = "F-1: fixture uses the pre-EI80 single-pair self-call; two-parameter tail loops are not built yet; revisit at the Foundation syntax pin (owner decision 2026-10-05)"]
fn test_iterate_factorial() {
    assert_lir_golden("iterate_factorial");
}

#[test]
#[ignore = "F-1: fixture uses the pre-EI80 single-pair self-call; two-parameter tail loops are not built yet; revisit at the Foundation syntax pin (owner decision 2026-10-05)"]
fn test_iterate_gcd() {
    assert_lir_golden("iterate_gcd");
}

#[test]
fn test_make_adder() {
    assert_lir_golden("make_adder");
}
