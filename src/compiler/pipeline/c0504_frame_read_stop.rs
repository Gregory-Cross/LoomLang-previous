// Fixed, hand-worked source oracles for the C0504 outside patch.
use super::*;
use crate::codegen::native_jit::{ExecutionOutcome, NativeClosureOutcome, NativeScalar};
use crate::lir::function::FunctionOrigin;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
fn run(name: &str, source: &str, input: i64, expected: i64, native_required: bool) {
    let directory =
        std::path::PathBuf::from(std::env::var("C0504_TEST_ROOT").expect("isolated test root"));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{name}_{}.loom", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let program = if name.ends_with("source_identity") {
        let context = crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["C0504".into()],
            vec!["Main".into()],
            Vec::new(),
        )
        .unwrap();
        crate::compiler::linker::Linker::new()
            .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
            .unwrap()
    } else {
        crate::compiler::linker::Linker::new()
            .link_unclassified(path.to_str().unwrap())
            .unwrap()
    };
    let session = CompilationSession::host_default();
    let lowered = BackendRegressionPipeline::new(&session)
        .lower_to_lir(program)
        .unwrap();
    let mut module = lowered.into_lir();
    let initializer = module
        .functions
        .iter()
        .find_map(|(id, f)| {
            (matches!(f.origin, FunctionOrigin::Source(_))
                && f.name == "main"
                && f.abi_signature.params.is_empty())
            .then_some(id)
        })
        .expect("main initializer");
    if std::env::var_os("C0504_DUMP").is_some() {
        println!("SCHEMAS {:#?}", module.closure_planning);
        for (_, f) in module.functions.iter() {
            println!("FUNCTION {} {:?}", f.name, f.origin);
            for (v, d) in f.values.iter() {
                println!("VALUE {v:?} {:?}", d.definition);
            }
            for (id, i) in f.instructions.iter() {
                println!("INST {id:?} {:?} -> {:?}", i.operation, i.results);
            }
        }
    }
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initialized = interpreter.call(initializer, &[]).unwrap();
    let RuntimeValue::Environment(env) = initialized[0] else {
        panic!("initializer result")
    };
    let RuntimeValue::Function(entry) = interpreter.heap.environments[env].captures[0] else {
        panic!("entry")
    };
    let result = interpreter
        .call(
            entry,
            &[RuntimeValue::Environment(env), RuntimeValue::I64(input)],
        )
        .unwrap();
    assert_eq!(
        result.as_slice(),
        &[RuntimeValue::I64(expected)],
        "hand oracle {name}"
    );
    println!("C0504 INTERPRETER {name} {input} {expected}");
    let root = RuntimeValue::Environment(env);
    if interpreter.is_live_root(&root) {
        interpreter.release_root(&root).unwrap();
    }
    interpreter.finish().unwrap();
    if name == "offset_mutation" {
        crate::lir::validator::LirValidator::validate(&module).unwrap();
        crate::compiler::storage_legalizer::c0504_check_chased_frames(&module)
            .expect("unmutated module must pass the stop");
        let (helper, capture) = module
            .functions
            .values()
            .find_map(|f| {
                let FunctionOrigin::ClosureHelper { helper } = f.origin else {
                    return None;
                };
                f.instructions.values().find_map(|i| match i.operation {
                    crate::lir::inst::Instruction::LoadCapture { capture, .. } if capture > 0 => {
                        Some((helper, capture))
                    }
                    _ => None,
                })
            })
            .unwrap();
        let field = module
            .closure_planning
            .resolve_helper_capture_components(helper, capture)[0]
            .field;
        let layout = module
            .closure_planning
            .plans
            .values()
            .find(|p| p.helper == helper)
            .unwrap()
            .layout;
        module.closure_planning.layouts[layout].fields[field.as_u32() as usize].offset += 8;
        println!("C0504 MUTATED one physical plan field offset by eight bytes");
        let error =
            crate::compiler::storage_legalizer::c0504_check_chased_frames(&module).unwrap_err();
        println!("C0504 REFUSED {name} {error:?}");
        assert!(matches!(
            error,
            LegalizationError::ChasedFrameSchemaMismatch {
                helper: actual_helper, capture: actual_capture, ..
            } if actual_helper == helper && actual_capture == capture
        ));
        return;
    }
    let target = module.selected_target.clone();
    let validated = OwnershipValidatedLirModule::validate(module).unwrap();
    match legalize_storage(validated, &target) {
        Err(error) => {
            println!("C0504 REFUSED {name} {error:?}");
            assert!(!native_required, "preservation row refused: {error:?}");
            assert!(
                matches!(error, LegalizationError::ChasedFrameSchemaMismatch { .. }),
                "unexpected refusal: {error:?}"
            );
        }
        Ok(legal) => {
            assert_ne!(name, "offset_mutation", "mutated offset escaped the stop");
            let artifact = native_jit::compile(legal).unwrap();
            let NativeClosureOutcome::Returned(handle) =
                artifact.create_closure(initializer, &[]).unwrap()
            else {
                panic!("native initializer trap")
            };
            let actual = handle.invoke(&[NativeScalar::I64(input)]).unwrap();
            println!("C0504 NATIVE {name} {input} {actual:?}");
            assert_eq!(
                actual,
                ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)]),
                "wrong native answer {name}"
            );
        }
    }
}
#[test]
fn row_control() {
    run(
        "control",
        r###"fn{main,{x},add{x,7}}
"###,
        0,
        7,
        true,
    );
}
#[test]
fn row_e1_no_callable() {
    run(
        "e1_no_callable",
        r###"fn{h,{a,b,p,d},add{a,d}}
fn{main,{x},h{x,1,{2,3},4}}
"###,
        0,
        4,
        true,
    );
}
#[test]
fn row_e6_callable_first() {
    run(
        "e6_callable_first",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{f,a,p,d},add{a,d}}
fn{main,{x},h{make{1},x,{2,3},4}}
"###,
        0,
        4,
        true,
    );
}
#[test]
fn row_e11b_call_outer() {
    run(
        "e11b_call_outer",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{g,f,p,d},g{d}}
fn{main,{x},h{make{add{x,1}},make{2},{make{3},3},4}}
"###,
        0,
        5,
        true,
    );
}
#[test]
fn row_r4_read_a_inline() {
    run(
        "r4_read_a_inline",
        r###"fn{h,{a,f,p,d},a}
fn{main,{x},h{x,fn{g,{y},add{x,y}},{2,3},4}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_r1_read_a() {
    run(
        "r1_read_a",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},a}
fn{main,{x},h{add{x,100},make{1},{2,3},4}}
"###,
        0,
        100,
        false,
    );
}
#[test]
fn row_r2_inline_closure() {
    run(
        "r2_inline_closure",
        r###"fn{h,{a,f,p,d},add{a,d}}
fn{main,{x},h{x,fn{g,{y},add{x,y}},{2,3},4}}
"###,
        0,
        4,
        false,
    );
}
#[test]
fn row_r5_other_inner() {
    run(
        "r5_other_inner",
        r###"fn{make,{k},fn{inner,{y},if{eq{y,0},k,add{k,y}}}}
fn{h,{a,f,p,d},add{a,d}}
fn{main,{x},h{x,make{1},{2,3},4}}
"###,
        0,
        4,
        false,
    );
}
#[test]
fn row_r6_big_inner() {
    run(
        "r6_big_inner",
        r###"fn{make,{k},fn{inner,{y},add{mul{add{k,y},add{k,add{y,y}}},mul{add{y,add{k,k}},add{add{y,y},add{k,add{k,y}}}}}}}
fn{h,{a,f,p,d},a}
fn{main,{x},h{add{x,100},make{1},{2,3},4}}
"###,
        0,
        100,
        false,
    );
}
#[test]
fn row_t2_pair_callable() {
    run(
        "t2_pair_callable",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},add{a,d}}
fn{main,{x},h{x,make{1},{2,3},4}}
"###,
        0,
        4,
        false,
    );
}
#[test]
fn row_e7b_triple_pair() {
    run(
        "e7b_triple_pair",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},add{a,d}}
fn{main,{x},h{x,make{1},{2,{3,4}},5}}
"###,
        0,
        5,
        false,
    );
}
#[test]
fn row_e9_bool_branch() {
    run(
        "e9_bool_branch",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},if{a,d,0}}
fn{main,{x},h{eq{x,1},make{1},{eq{x,0},3},4}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_t1_bool_middle() {
    run(
        "t1_bool_middle",
        r###"fn{h,{a,b,c},add{a,c}}
fn{main,{x},h{5,eq{x,0},7}}
"###,
        0,
        12,
        false,
    );
}
#[test]
fn row_e2_no_pair() {
    run(
        "e2_no_pair",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,d},add{a,d}}
fn{main,{x},h{x,make{1},4}}
"###,
        0,
        4,
        false,
    );
}
#[test]
#[ignore = "naming-patch evidence only"]
fn row_b_w_callable_chain() {
    run(
        "b_w_callable_chain",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,c,d},add{a,add{c,d}}}
fn{main,{x},h{x,make{1},2,3}}
"###,
        0,
        5,
        false,
    );
}
#[test]
#[ignore = "naming-patch evidence only"]
fn row_e5_pair_then_callable() {
    run(
        "e5_pair_then_callable",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,p,f,d},add{a,d}}
fn{main,{x},h{x,{2,3},make{1},4}}
"###,
        0,
        4,
        false,
    );
}
#[test]
#[ignore = "naming-patch evidence only"]
fn row_e7_larger_pair() {
    run(
        "e7_larger_pair",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,b,f,p,d},add{a,d}}
fn{main,{x},h{x,1,make{1},{2,{3,4}},5}}
"###,
        0,
        5,
        false,
    );
}
#[test]
#[ignore = "naming-patch evidence only"]
fn row_e8_more_params() {
    run(
        "e8_more_params",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d,e},add{a,add{d,e}}}
fn{main,{x},h{x,make{1},{2,3},4,5}}
"###,
        0,
        9,
        false,
    );
}
#[test]
fn row_r1() {
    run(
        "R1",
        r###"fn{h,{b,p,d},if{b,d,0}}
fn{main,{x},h{eq{x,1},{eq{x,0},3},4}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_r2() {
    run(
        "R2",
        r###"fn{h,{b,p,d},if{b,d,0}}
fn{main,{x},h{eq{x,0},{eq{x,1},3},4}}
"###,
        0,
        4,
        false,
    );
}
// This is an inherited ownership refusal, not evidence for the frame stop.
// Update this row when lowering supplies a sink for the unused captured f.
// Neither engine is allowed to execute this source.
#[test]
fn row_r3_inherited_unused_closure_refused() {
    inherited_refusal(
        "R3_inherited",
        r###"fn{h,{a,f},let{p,{2,3},let{d,4,add{a,d}}}}
fn{main,{x},h{x,fn{g,{y},add{x,y}}}}
"###,
        "Function %closure_19 ownership: owned token 1 has no ownership sink",
    );
}

// Keep h's {a,f} argument frame, pair p, integer d and add{a,d} unchanged.
// Replacing p's 2 with f{2} supplies f's sink before the nested lets.
// At input 0, p is still {2,3}; the export Interpreter confirmed answer 4.
#[test]
fn row_r3_used_closure_frame() {
    run(
        "R3_used_closure_frame",
        r###"fn{h,{a,f},let{p,{f{2},3},let{d,4,add{a,d}}}}
fn{main,{x},h{x,fn{g,{y},add{x,y}}}}
"###,
        0,
        4,
        false,
    );
}

// A reduced witness: no a, pair, d, add or let remains in h.
#[test]
fn row_r3_reduced_unused_closure_refused() {
    inherited_refusal(
        "R3_reduced",
        r###"fn{h,{f},0}
fn{main,{x},h{fn{g,{y},add{x,y}}}}
"###,
        "Function %closure_0 ownership: owned token 1 has no ownership sink",
    );
}

fn inherited_refusal(name: &str, source: &str, exact: &str) {
    let directory =
        std::path::PathBuf::from(std::env::var("C0504_TEST_ROOT").expect("isolated test root"));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{name}_{}.loom", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let program = crate::compiler::linker::Linker::new()
        .link_unclassified(path.to_str().unwrap())
        .unwrap();
    let session = CompilationSession::host_default();
    let module = BackendRegressionPipeline::new(&session)
        .lower_to_lir(program)
        .unwrap()
        .into_lir();
    let error = match Interpreter::validate(&module) {
        Ok(_) => panic!("inherited refusal unexpectedly admitted before execution"),
        Err(error) => error,
    };
    let prefix = "LIR validation failed before interpretation: ";
    let diagnostic = error
        .strip_prefix(prefix)
        .expect("validation-stage refusal");
    assert_eq!(diagnostic, exact, "exact inherited diagnostic");
    println!("C0506 INHERITED_INTERPRETER_REFUSAL {name} {diagnostic}");
    // Native admission uses the same LIR validation; no legalizer, native
    // compiler, initializer, or entry invocation is called on this path.
    let native_error = crate::lir::validated::OwnershipValidatedLirModule::validate(module)
        .expect_err("inherited native admission must refuse before execution");
    assert_eq!(format!("{native_error:#}"), diagnostic);
    println!("C0506 INHERITED_NATIVE_ADMISSION_REFUSAL {name} {diagnostic}");
}
#[test]
fn row_r4() {
    run(
        "R4",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,b,p,q,d},a}
fn{main,{x},h{add{x,100},7,{make{1},3},{4,{5,6}},8}}
"###,
        0,
        100,
        false,
    );
}
#[test]
fn row_r5() {
    run(
        "R5",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{g,a,p,d},g{d}}
fn{main,{x},h{make{add{x,1}},7,{make{3},3},4}}
"###,
        0,
        5,
        false,
    );
}
#[test]
fn row_r6() {
    run(
        "R6",
        r###"fn{h,{a,f,p,d},let{k,fn{g2,{y},add{a,y}},k{7}}}
fn{main,{x},h{x,fn{g,{y},add{x,y}},{2,3},{4,{5,6}}}}
"###,
        0,
        7,
        false,
    );
}
#[test]
fn row_r7() {
    run(
        "R7",
        r###"fn{h,{a,f,p,d},let{s,fn{loop,{i},if{eq{i,0},a,loop{sub{i,1}}}},s{2}}}
fn{main,{x},h{x,fn{g,{y},add{x,y}},{2,3},{4,{5,6}}}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_r8() {
    run(
        "R8",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},if{a,d,0}}
fn{main,{x},h{eq{x,1},make{1},{eq{x,0},eq{x,2}},4}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_r9() {
    run(
        "R9",
        r###"fn{main,{x},let{b,eq{x,1},let{p,{eq{x,0},3},let{d,4,if{b,d,0}}}}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_r10() {
    run(
        "R10",
        r###"fn{main,{x},let{b,eq{x,0},let{p,{eq{x,1},3},let{d,4,if{b,d,0}}}}}
"###,
        0,
        4,
        false,
    );
}
#[test]
fn row_e11b_call_outer_input1() {
    run(
        "e11b_call_outer_input1",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{g,f,p,d},g{d}}
fn{main,{x},h{make{add{x,1}},make{2},{make{3},3},4}}
"###,
        1,
        6,
        true,
    );
}
#[test]
fn row_e9_bool_branch_input1() {
    run(
        "e9_bool_branch_input1",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,f,p,d},if{a,d,0}}
fn{main,{x},h{eq{x,1},make{1},{eq{x,0},3},4}}
"###,
        1,
        4,
        false,
    );
}
#[test]
fn row_r7_source_identity() {
    run(
        "r7_source_identity",
        r###"fn{h,{a,f,p,d},let{s,fn{loop,{i},if{eq{i,0},a,loop{sub{i,1}}}},s{2}}}
fn{main,{x},h{x,fn{g,{y},add{x,y}},{2,3},{4,{5,6}}}}
"###,
        0,
        0,
        false,
    );
}
#[test]
fn row_offset_mutation() {
    run(
        "offset_mutation",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{g,f,p,d},g{d}}
fn{main,{x},h{make{add{x,1}},make{2},{make{3},3},4}}
"###,
        0,
        5,
        false,
    );
}

#[test]
fn row_k1_bqi_helper() {
    run(
        "BQI_t1_H_plain",
        r###"fn{h,{a,b,c},if{a,101,201}}
fn{main,{x},h{eq{x,0},{eq{x,1},add{x,26}},add{x,31}}}
"###,
        0,
        101,
        false,
    );
}

#[test]
fn row_k1_bqi_lets_lit() {
    run(
        "BQI_t1_K2_plain",
        r###"fn{main,{x},let{a,eq{x,0},let{b,{eq{1,2},26},let{c,31,if{a,101,201}}}}}
"###,
        0,
        101,
        false,
    );
}

#[test]
fn row_k2_ifpi_helper() {
    run(
        "IFPI_t1_H_plain",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,b,c,d},add{a,1000}}
fn{main,{x},h{add{x,11},make{add{x,23}},{add{x,34},add{x,35}},add{x,41}}}
"###,
        0,
        1011,
        false,
    );
}

#[test]
fn row_k3_firi_helper() {
    run(
        "FIRI_t1_H_plain",
        r###"fn{make,{k},fn{inner,{y},add{k,y}}}
fn{h,{a,b,c,d},a{5}}
fn{main,{x},h{make{add{x,13}},add{x,21},{make{add{x,37}},add{x,38}},add{x,41}}}
"###,
        0,
        18,
        false,
    );
}
