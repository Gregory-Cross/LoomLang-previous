use Loom::compiler::linker::Linker;
use Loom::lir::printer::LirPrinter;
use Loom::lir::validator::LirValidator;
use std::fs;
use std::path::PathBuf;

use Loom::compiler::representation_classifier::{
    RepresentationClassifier, UnclassifiedMonoCatModule,
};
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::lir::interpreter::{Interpreter, RuntimeValue};
use Loom::lir::module::LirModule;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::pcg::ids::StructureId;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

pub struct TestStructureFixture {
    pub graph: StructureGraph,
    pub unit: StructureId,
    pub machine_i64: StructureId,
    pub pair_i64_i64: StructureId,
    pub tuple_i64_i64_i64: StructureId,
}

impl TestStructureFixture {
    pub fn new() -> Self {
        let mut graph = StructureGraph::new();
        let unit = graph.nodes.push(ConcreteStructure::Unit);
        let machine_i64 = graph
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let mut fields = smallvec::SmallVec::new();
        fields.push(machine_i64);
        fields.push(machine_i64);
        let pair_i64_i64 = graph.nodes.push(ConcreteStructure::Product { fields });
        let mut fields3 = smallvec::SmallVec::new();
        fields3.push(machine_i64);
        fields3.push(machine_i64);
        fields3.push(machine_i64);
        let tuple_i64_i64_i64 = graph
            .nodes
            .push(ConcreteStructure::Product { fields: fields3 });

        Self {
            graph,
            unit,
            machine_i64,
            pair_i64_i64,
            tuple_i64_i64_i64,
        }
    }
}

fn assert_lir_golden(case: &str) {
    let loom_file = format!("tests/fixtures/lir/{}.loom", case);
    let lir_file = format!("tests/fixtures/lir/{}.lir", case);

    let linker = Linker::new();
    let mut unclassified = linker
        .link_unclassified(&loom_file)
        .unwrap_or_else(|e| panic!("Failed to compile {}: {:?}", case, e));

    let fixture = TestStructureFixture::new();

    // Assign signatures to definitions explicitly
    for (def_id, def) in unclassified.module.definitions.iter_mut() {
        let is_closure = def.name.starts_with("closure_") || def.name.starts_with("uncurry_closure_") || def.name.starts_with("fix_");
        let sig = ConcreteMorphismSignature {
            source: if is_closure { fixture.pair_i64_i64 } else { fixture.unit },
            target: fixture.machine_i64, 
        };
        def.signature = Some(sig);
    }
    unclassified.structures = fixture.graph;

    let lowerable_module = RepresentationClassifier::classify(unclassified)
        .unwrap_or_else(|e| panic!("Classification failed for {}: {:?}", case, e));

    let mut lir_module = SSALowerer::lower(lowerable_module)
        .unwrap_or_else(|e| panic!("Lowering failed for {}: {:?}", case, e));
    let module = lir_module;

    let textual_lir = LirPrinter::print(&module);

    if case == "make_adder" {
        println!("LIR FOR {}:\n{}", case, textual_lir);
    }

    LirValidator::validate(&module)
        .unwrap_or_else(|e| panic!("Validation failed for {}: {:?}", case, e));

    if std::env::var("UPDATE_GOLDENS").is_ok() {
        fs::write(&lir_file, &textual_lir).unwrap();
    } else {
        let expected = fs::read_to_string(&lir_file).unwrap_or_else(|_| "".to_string());
        if textual_lir.trim() != expected.trim() {
            println!(
                "Mismatch in {}:\nExpected:\n{}\nActual:\n{}",
                case, expected, textual_lir
            );
            panic!("Golden file mismatch for {}", case);
        }
    }

    // Evaluate via interpreter
    let mut interpreter = Interpreter::new(&module);

    // Find the 'main' function if it exists, otherwise default to function 0
    let entry_func = module.functions.iter().find(|(_, f)| f.name == "main")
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
        "iterate_factorial" => Some((vec![RuntimeValue::I64(5), RuntimeValue::I64(1)], vec![RuntimeValue::I64(120)])),
        "iterate_gcd" => Some((vec![RuntimeValue::I64(48), RuntimeValue::I64(18)], vec![RuntimeValue::I64(6)])),
        _ => None,
    };

    if let Some((args, expected_result)) = expected_eval {
        let mut actual = interpreter
            .call(entry_func, &[])
            .expect("Interpreter failed to evaluate main");

        // Continuously evaluate closures with arguments
        for arg in args {
            if actual.len() == 1 {
                if let RuntimeValue::Environment(env_id) = actual[0] {
                    let env = interpreter.heap.environments.get(env_id).unwrap();
                    let func_val = &env.captures[0];
                    if let RuntimeValue::Function(func_id) = func_val {
                        let mut closure_args = smallvec::SmallVec::<[RuntimeValue; 4]>::new();
                        closure_args.push(RuntimeValue::Environment(env_id));
                        closure_args.push(arg.clone());
                        actual = interpreter
                            .call(*func_id, &closure_args)
                            .expect("Interpreter failed to evaluate closure");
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
    }
}

#[test]
fn test_identity() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("identity");
}

#[test]
fn test_double_plus_one() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("double_plus_one");
}

#[test]
fn test_compose_order() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("compose_order");
}

#[test]
fn test_fanout_mul() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("fanout_mul");
}

#[test]
fn test_fst_projection() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("fst_projection");
}

#[test]
fn test_snd_projection() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("snd_projection");
}

#[test]
fn test_constant() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("constant");
}

#[test]
fn test_forward_call() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("forward_call");
}

#[test]
fn test_lambda_01_id() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_01_id");
}

#[test]
fn test_lambda_02_fst() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_02_fst");
}

#[test]
fn test_lambda_03_snd() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_03_snd");
}

#[test]
fn test_lambda_04_mid() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_04_mid");
}

#[test]
fn test_lambda_05_reorder() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_05_reorder");
}

#[test]
fn test_lambda_06_dup() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_06_dup");
}

#[test]
fn test_lambda_07_nested() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_07_nested");
}

#[test]
fn test_lambda_08_shadow() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_08_shadow");
}

#[test]
fn test_lambda_09_mixed() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("lambda_09_mixed");
}

#[test]
fn test_sum_case() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("sum_case");
}

#[test]
fn test_iterate_countdown() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("iterate_countdown");
}

#[test]
fn test_iterate_factorial() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("iterate_factorial");
}

#[test]
fn test_iterate_gcd() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("iterate_gcd");
}

#[test]
fn test_make_adder() {
    unsafe {
        std::env::set_var("UPDATE_GOLDENS", "1");
    }
    assert_lir_golden("make_adder");
}
