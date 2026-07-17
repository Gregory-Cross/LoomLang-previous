use Loom::codegen::native_jit::{
    self, ExecutionOutcome, NativeClosureOutcome, NativeRootDisposition, NativeScalar,
    NativeTrapCode, NormalizedOwnershipEvent,
};
use Loom::compiler::linker::Linker;
use Loom::compiler::representation_classifier::{
    RepresentationClassifier, UnclassifiedMonoCatModule,
};
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::compiler::storage_legalizer::{
    legalize_backend_ownership_cfg, legalize_storage, refresh_backend_provenance,
};
use Loom::lir::backend_legal::{
    BackendBlock, BackendInstruction, BackendInstructionData, BackendLegalFunction,
    BackendTerminator, BackendValueData, BackendValueDefinition,
};
use Loom::lir::function::FunctionOrigin;
use Loom::lir::inst::{Instruction, IntCondition};
use Loom::lir::interpreter::{Interpreter, OwnershipEvent, RuntimeValue};
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::lir::validated::OwnershipValidatedLirModule;
use Loom::pcg::arena::{MonoCatGraph, SourceAnchor};
use Loom::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention, SemanticObject};
use Loom::pcg::ids::{BoundId, DefId, StructureId};
use Loom::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

struct Structures {
    graph: StructureGraph,
    unit: StructureId,
    i64: StructureId,
    closure: StructureId,
    closure_and_i64: StructureId,
    closure_and_two_i64: StructureId,
    closure_and_closure: StructureId,
    pair_i64_i64: StructureId,
    tuple_i64_i64_i64: StructureId,
}

fn declare_i64_callable_protocol(module: &mut MonoCatModule, definition: DefId) {
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(signature);
    module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
}

fn structures() -> Structures {
    let mut graph = StructureGraph::new();
    let unit = graph.nodes.push(ConcreteStructure::Unit);
    let i64 = graph
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let closure = graph.nodes.push(ConcreteStructure::Closure);
    let closure_and_i64 = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure, i64],
    });
    let closure_and_two_i64 = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure, i64, i64],
    });
    let closure_and_closure = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure, closure],
    });
    let pair_i64_i64 = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![i64, i64],
    });
    let tuple_i64_i64_i64 = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![i64, i64, i64],
    });
    Structures {
        graph,
        unit,
        i64,
        closure,
        closure_and_i64,
        closure_and_two_i64,
        closure_and_closure,
        pair_i64_i64,
        tuple_i64_i64_i64,
    }
}

fn lower(case: &str) -> Loom::lir::LirModule {
    let path = format!("tests/fixtures/lir/{case}.loom");
    let mut unclassified = Linker::new().link_unclassified(&path).unwrap();
    let fixture = structures();
    let definitions = unclassified.module.definitions.keys().collect::<Vec<_>>();
    let shared_callable_helper = case
        .starts_with("wrap_shared")
        .then(|| {
            unclassified
                .module
                .definitions
                .iter()
                .find(|(_, definition)| definition.name.starts_with("use_"))
                .and_then(|(_, definition)| {
                    match unclassified.module.graph.get_node(definition.root) {
                        Some(MonoCatNode::CatCurry { func, .. }) => Some(*func),
                        _ => None,
                    }
                })
        })
        .flatten();
    for definition in definitions {
        let data = &unclassified.module.definitions[definition];
        let iterate_source = match unclassified.module.graph.get_node(data.root) {
            Some(MonoCatNode::CatIterate { .. }) => match case {
                "iterate_countdown" => Some(fixture.closure_and_i64),
                "iterate_factorial" | "iterate_gcd" => Some(fixture.closure_and_two_i64),
                _ => None,
            },
            _ => None,
        };
        let returns_closure = matches!(
            unclassified.module.graph.get_node(data.root),
            Some(MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. })
        );
        let accepts_callable = match unclassified.module.graph.get_node(data.root) {
            Some(MonoCatNode::CatCurry { func, .. }) => match unclassified
                .module
                .graph
                .get_node(unclassified.module.definitions[*func].root)
            {
                Some(MonoCatNode::CatEval { closure, .. }) => !matches!(
                    unclassified.module.graph.get_node(*closure),
                    Some(MonoCatNode::CatConstant(_))
                ),
                _ => false,
            },
            _ => false,
        };
        let source = if shared_callable_helper == Some(definition) {
            fixture.closure_and_closure
        } else {
            iterate_source.unwrap_or_else(|| match data.kind {
                DefinitionKind::GlobalInitializer => fixture.unit,
                DefinitionKind::Closure if accepts_callable => fixture.closure_and_closure,
                DefinitionKind::Closure => match data.user_parameter_count {
                    1 => fixture.closure_and_i64,
                    2 => fixture.closure_and_two_i64,
                    count => panic!("unsupported closure fixture arity {count}"),
                },
                DefinitionKind::Function => match data.user_parameter_count {
                    0 => fixture.unit,
                    1 => fixture.i64,
                    2 => fixture.pair_i64_i64,
                    3 => fixture.tuple_i64_i64_i64,
                    count => panic!("unsupported function fixture arity {count}"),
                },
            })
        };
        unclassified.module.definitions[definition].signature = Some(ConcreteMorphismSignature {
            source,
            target: if returns_closure {
                fixture.closure
            } else {
                fixture.i64
            },
        });
    }
    unclassified.structures = fixture.graph;
    Loom::compiler::semantic_signature::derive(
        &mut unclassified.module,
        &mut unclassified.structures,
    )
    .expect("native fixture callable identity derivation");
    let signed = unclassified.into_signed().unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();
    SSALowerer::lower(classified).unwrap()
}

fn scalar_entry(
    module: &Loom::lir::LirModule,
    cases: &[Vec<i64>],
) -> (Loom::lir::ids::LirFunctionId, Vec<i64>) {
    let (entry, environment) = callable_entry(module);
    let mut interpreter = Interpreter::new(module);
    let results = cases
        .iter()
        .map(|arguments| {
            let mut call = vec![RuntimeValue::Environment(environment)];
            call.extend(arguments.iter().copied().map(RuntimeValue::I64));
            let result = interpreter.call(entry, &call).unwrap();
            let RuntimeValue::I64(value) = result[0] else {
                panic!("fixture did not return i64")
            };
            value
        })
        .collect();
    (entry, results)
}

fn callable_entry(
    module: &Loom::lir::LirModule,
) -> (
    Loom::lir::ids::LirFunctionId,
    Loom::lir::interpreter::EnvironmentHandle,
) {
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .expect("fixture initializer");
    let mut interpreter = Interpreter::new(module);
    let initialized = interpreter.call(initializer, &[]).unwrap();
    let RuntimeValue::Environment(environment) = initialized[0] else {
        panic!("fixture initializer did not return a callable")
    };
    let RuntimeValue::Function(entry) = interpreter.heap.environments[environment].captures[0]
    else {
        panic!("fixture callable has no function reference")
    };
    (entry, environment)
}

fn interpreted_heap_adder(
    module: &Loom::lir::LirModule,
    captured: i64,
    arguments: &[i64],
) -> (Vec<i64>, Vec<NormalizedOwnershipEvent>) {
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let mut interpreter = Interpreter::new(module);
    let initialized = interpreter.call(initializer, &[]).unwrap();
    let RuntimeValue::Environment(factory_environment) = initialized[0] else {
        panic!("initializer did not return a closure")
    };
    let RuntimeValue::Function(factory) =
        interpreter.heap.environments[factory_environment].captures[0]
    else {
        panic!("factory closure has no code")
    };
    let produced = interpreter
        .call(
            factory,
            &[
                RuntimeValue::Environment(factory_environment),
                RuntimeValue::I64(captured),
            ],
        )
        .unwrap();
    let RuntimeValue::Environment(environment) = produced[0] else {
        panic!("make_adder did not return a closure")
    };
    let layout = interpreter.heap.environments[environment].layout;
    let RuntimeValue::Function(entry) = interpreter.heap.environments[environment].captures[0]
    else {
        panic!("returned closure has no code")
    };
    let values = arguments
        .iter()
        .map(|argument| {
            let result = interpreter
                .call(
                    entry,
                    &[
                        RuntimeValue::Environment(environment),
                        RuntimeValue::I64(*argument),
                    ],
                )
                .unwrap();
            let RuntimeValue::I64(value) = result[0] else {
                panic!("returned closure did not produce i64")
            };
            value
        })
        .collect::<Vec<_>>();
    interpreter
        .release_root(&RuntimeValue::Environment(environment))
        .unwrap();
    let mut normalized = Vec::new();
    for event in &interpreter.ownership_events {
        match event {
            OwnershipEvent::HeapEnvironmentAllocated { object, .. } if *object == environment => {
                normalized.push(NormalizedOwnershipEvent::Allocate { object: 0, layout });
                normalized.push(NormalizedOwnershipEvent::Publish { object: 0 });
                normalized.extend(
                    arguments
                        .iter()
                        .map(|_| NormalizedOwnershipEvent::Invoke { object: 0 }),
                );
            }
            OwnershipEvent::Released { object } if *object == environment => {
                normalized.push(NormalizedOwnershipEvent::Release { object: 0 });
            }
            OwnershipEvent::EnvironmentDestroyed { object } if *object == environment => {
                normalized.push(NormalizedOwnershipEvent::DropBegin { object: 0 });
                normalized.push(NormalizedOwnershipEvent::Free { object: 0 });
            }
            _ => {}
        }
    }
    assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
    (values, normalized)
}

fn compile_case(case: &str) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
    let module = lower(case);
    let (entry, _) = callable_entry(&module);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    (native_jit::compile(legal).unwrap(), entry)
}

fn append_backend_instruction(
    function: &mut BackendLegalFunction,
    operation: BackendInstruction,
    prototype: Loom::lir::ids::BackendValueId,
) -> (
    Loom::lir::ids::BackendInstId,
    Loom::lir::ids::BackendValueId,
) {
    let instruction = Loom::lir::ids::BackendInstId::from_u32(function.instructions.len() as u32);
    let prototype = &function.values[prototype];
    let result = function.values.push(BackendValueData {
        representation: prototype.representation,
        kind: prototype.kind,
        ownership: prototype.ownership,
        ownership_atom: prototype.ownership_atom,
        definition: BackendValueDefinition::InstructionResult {
            instruction,
            index: 0,
        },
        provenance: prototype.provenance.clone(),
    });
    let actual = function.instructions.push(BackendInstructionData {
        operation,
        results: smallvec::smallvec![result],
        provenance: function.provenance.clone(),
    });
    assert_eq!(instruction, actual);
    (instruction, result)
}

fn lower_apply_immediately(
    trapping: bool,
) -> (Loom::lir::LirModule, Loom::lir::ids::LirFunctionId) {
    let mut structures = StructureGraph::new();
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, i64_structure],
    });

    let mut graph = MonoCatGraph::new();
    let first_projection = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let captured_x = graph.add_node(
        MonoCatNode::CatCompose {
            outer: first_projection,
            inner: first_projection,
        },
        SourceAnchor::default(),
    );
    let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let primitive_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: captured_x,
            right: argument,
        },
        SourceAnchor::default(),
    );
    let primitive = graph.add_node(
        MonoCatNode::CatPrimitive {
            name: if trapping { "div" } else { "add" }.into(),
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let helper_root = graph.add_node(
        MonoCatNode::CatCompose {
            outer: primitive,
            inner: primitive_arguments,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: if trapping {
            "apply_trapping.helper".into()
        } else {
            "apply_immediately.helper".into()
        },
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    declare_i64_callable_protocol(&mut module, helper);
    let closure_site = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let argument = module.graph.add_node(
        MonoCatNode::CatConstant(if trapping { "0" } else { "3" }.into()),
        SourceAnchor::default(),
    );
    let caller_root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: closure_site,
            arguments: smallvec::smallvec![argument],
        },
        SourceAnchor::default(),
    );
    let caller_definition = module.definitions.push(MonoCatDefinition {
        name: if trapping {
            "apply_trapping".into()
        } else {
            "apply_immediately".into()
        },
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: caller_root,
        signature: Some(ConcreteMorphismSignature {
            source: i64_structure,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let signed = UnclassifiedMonoCatModule { module, structures }
        .into_signed()
        .unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();
    let lir = SSALowerer::lower(classified).unwrap();
    let caller = lir
        .functions
        .iter()
        .find(|(_, function)| function.source_def_id() == Some(caller_definition))
        .map(|(function, _)| function)
        .unwrap();
    (lir, caller)
}

fn lower_apply_two_captures() -> (Loom::lir::LirModule, Loom::lir::ids::LirFunctionId) {
    let mut structures = StructureGraph::new();
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let pair = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![i64_structure, i64_structure],
    });
    let closure = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure, i64_structure],
    });
    let mut graph = MonoCatGraph::new();
    let closure_projection = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let capture_zero_projection = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let capture_one_projection = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let capture_zero = graph.add_node(
        MonoCatNode::CatCompose {
            outer: capture_zero_projection,
            inner: closure_projection,
        },
        SourceAnchor::default(),
    );
    let capture_one = graph.add_node(
        MonoCatNode::CatCompose {
            outer: capture_one_projection,
            inner: closure_projection,
        },
        SourceAnchor::default(),
    );
    let add_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: capture_zero,
            right: capture_one,
        },
        SourceAnchor::default(),
    );
    let add = graph.add_node(
        MonoCatNode::CatPrimitive {
            name: "add".into(),
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let helper_root = graph.add_node(
        MonoCatNode::CatCompose {
            outer: add,
            inner: add_arguments,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "apply_two.helper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    declare_i64_callable_protocol(&mut module, helper);
    let closure_site = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0), BoundId::from_u32(1)],
        },
        SourceAnchor::default(),
    );
    let zero = module.graph.add_node(
        MonoCatNode::CatConstant("0".into()),
        SourceAnchor::default(),
    );
    let root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: closure_site,
            arguments: smallvec::smallvec![zero],
        },
        SourceAnchor::default(),
    );
    let definition = module.definitions.push(MonoCatDefinition {
        name: "apply_two".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 2,
        root,
        signature: Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let signed = UnclassifiedMonoCatModule { module, structures }
        .into_signed()
        .unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();
    let lir = SSALowerer::lower(classified).unwrap();
    let caller = lir
        .functions
        .iter()
        .find(|(_, function)| function.source_def_id() == Some(definition))
        .map(|(function, _)| function)
        .unwrap();
    (lir, caller)
}

fn differential(
    case: &str,
    cases: &[Vec<i64>],
    expected: &[i64],
) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
    let module = lower(case);
    let (entry, interpreted) = scalar_entry(&module, cases);
    assert_eq!(
        interpreted, expected,
        "interpreter result changed for the locked {case} oracle"
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(artifact.target(), &target);
    for (arguments, expected) in cases.iter().zip(interpreted) {
        let arguments = arguments
            .iter()
            .copied()
            .map(NativeScalar::I64)
            .collect::<Vec<_>>();
        assert_eq!(
            artifact.invoke(entry, &arguments).unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)]),
            "interpreter/JIT mismatch for {case}"
        );
    }
    assert!(artifact.audit(entry).unwrap().verified);
    (artifact, entry)
}

#[test]
fn jit_double_plus_one_matches_interpreter() {
    let (artifact, entry) = differential("double_plus_one", &[vec![4]], &[9]);
    let clif = artifact.clif(entry).unwrap();
    assert!(clif.find("imul").unwrap() < clif.find("iadd").unwrap());
}

#[test]
fn jit_sum_case_matches_both_interpreter_branches() {
    let (artifact, entry) = differential("native_sum_case", &[vec![0], vec![1]], &[10, 20]);
    let audit = artifact.audit(entry).unwrap();
    assert_eq!(audit.branch_edges, 2);
    assert_eq!(audit.jump_edges, 2);
}

#[test]
fn jit_countdown_matches_interpreter_loop() {
    let (artifact, entry) = differential("iterate_countdown", &[vec![5]], &[0]);
    let audit = artifact.audit(entry).unwrap();
    assert!(audit.block_count >= 6);
    assert!(audit.jump_edges >= 3);
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.max_block_parameter_components, 2);
    assert_eq!(audit.max_edge_argument_components, 2);
}

#[test]
fn jit_factorial_matches_interpreter_loop() {
    let (artifact, entry) = differential("iterate_factorial", &[vec![5, 1]], &[120]);
    let audit = artifact.audit(entry).unwrap();
    assert!(audit.block_count >= 6);
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.max_block_parameter_components, 3);
    assert_eq!(audit.max_edge_argument_components, 3);
    assert!(artifact.clif(entry).unwrap().contains("imul"));
}

#[test]
fn jit_gcd_matches_interpreter_with_guarded_remainder() {
    let (artifact, entry) = differential("iterate_gcd", &[vec![48, 18]], &[6]);
    let audit = artifact.audit(entry).unwrap();
    assert_eq!(audit.guarded_remainders, 1);
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.max_block_parameter_components, 3);
    assert_eq!(audit.max_edge_argument_components, 3);
    let clif = artifact.clif(entry).unwrap();
    let remainder = clif.find("srem").unwrap();
    assert!(clif[..remainder].contains("brif"));
    assert!(
        !clif
            .lines()
            .any(|line| line.trim_start().starts_with("trap"))
    );
}

#[test]
fn jit_division_matches_interpreter_with_explicit_guards() {
    let (artifact, entry) = differential("native_division", &[vec![20], vec![-21]], &[5, -5]);
    let audit = artifact.audit(entry).unwrap();
    assert_eq!(audit.guarded_divisions, 1);
    let clif = artifact.clif(entry).unwrap();
    let division = clif.find("sdiv").unwrap();
    assert!(clif[..division].matches("brif").count() >= 2);
    assert!(
        !clif
            .lines()
            .any(|line| line.trim_start().starts_with("trap"))
    );
}

#[test]
fn jit_reports_division_by_zero_without_crossing_ffi_with_a_hardware_trap() {
    let (artifact, entry) = compile_case("native_division_by_zero");
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(7)]).unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
}

#[test]
fn jit_reports_signed_division_overflow() {
    let (artifact, entry) = compile_case("native_division_overflow");
    assert_eq!(
        artifact
            .invoke(entry, &[NativeScalar::I64(i64::MIN)])
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::SignedDivisionOverflow)
    );
}

#[test]
fn host_output_is_untouched_when_native_execution_fails() {
    let (artifact, entry) = compile_case("native_division_by_zero");
    let sentinel = NativeScalar::I64(0x5a5a_1234_4321_5a5a);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(7)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
    assert_eq!(output, [sentinel]);
}

#[test]
fn signed_remainder_overflow_case_returns_zero() {
    let (artifact, entry) = compile_case("native_remainder_overflow");
    assert_eq!(
        artifact
            .invoke(entry, &[NativeScalar::I64(i64::MIN)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(0)])
    );
}

#[test]
fn jit_call_static_uses_the_declaration_signature() {
    let module = lower("double_plus_one");
    let (entry, interpreted) = scalar_entry(&module, &[vec![4]]);
    assert_eq!(interpreted, [9]);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let initializer = legal
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.physical_abi.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let initializer_entry = legal.functions[initializer].entry_block.unwrap();
    let BackendTerminator::Return { values } = legal.functions[initializer].blocks
        [initializer_entry]
        .terminator
        .as_ref()
        .unwrap()
    else {
        panic!("initializer does not return its static callable")
    };
    let returned = values[0];
    let representation = legal.functions[initializer].values[returned].representation;
    let kind = legal.functions[initializer].values[returned].kind;
    let provenance = legal.functions[entry].provenance.clone();
    let function = &mut legal.functions[entry];
    let block = function.entry_block.unwrap();
    let instruction = Loom::lir::ids::BackendInstId::from_u32(function.instructions.len() as u32);
    let result = function.values.push(BackendValueData {
        representation,
        kind,
        ownership: Loom::lir::function::ValueOwnership::Static,
        ownership_atom: Default::default(),
        definition: BackendValueDefinition::InstructionResult {
            instruction,
            index: 0,
        },
        provenance: provenance.clone(),
    });
    let actual_instruction = function.instructions.push(BackendInstructionData {
        operation: BackendInstruction::CallStatic {
            function: initializer,
            args: smallvec::smallvec![],
        },
        results: smallvec::smallvec![result],
        provenance,
    });
    assert_eq!(actual_instruction, instruction);
    function.blocks[block].instructions.insert(0, instruction);

    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(artifact.audit(entry).unwrap().static_calls, 1);
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(4)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(9)])
    );
}

#[test]
fn jit_returns_static_closure_and_invokes_it_through_generated_wrapper() {
    let module = lower("double_plus_one");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let result_plan = &legal.functions[initializer].physical_abi.host_results;
    assert_eq!(
        result_plan
            .components
            .iter()
            .map(|component| component.ty)
            .collect::<Vec<_>>(),
        [
            Loom::lir::types::LirType::FunctionRef,
            Loom::lir::types::LirType::EnvironmentRef,
        ]
    );
    assert_eq!(result_plan.components[0].component, 0);
    assert_eq!(result_plan.components[1].component, 1);
    assert!(result_plan.components[1].offset > result_plan.components[0].offset);
    assert!(legal.descriptors.is_empty());
    let artifact = native_jit::compile(legal).unwrap();
    let closure = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("closure factory trapped: {trap:?}"),
    };
    assert_eq!(closure.disposition(), NativeRootDisposition::ImmortalStatic);

    // The handle owns the artifact tether. Its generated invocation wrapper
    // remains valid after the caller releases the original artifact value.
    drop(artifact);
    assert_eq!(
        closure.invoke(&[NativeScalar::I64(4)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(9)])
    );
}

#[test]
fn native_rejects_overlapping_callable_result_plan() {
    let module = lower("double_plus_one");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    legal.functions[initializer]
        .physical_abi
        .host_results
        .components[1]
        .offset = 0;
    assert!(matches!(
        native_jit::compile(legal),
        Err(native_jit::NativeJitError::UnsupportedValueShape(_))
    ));
}

#[test]
fn jit_make_adder_uses_owned_heap_root_and_reclaims_it_exactly_once() {
    let module = lower("heap_make_adder");
    let (interpreted, interpreter_trace) = interpreted_heap_adder(&module, 5, &[3, 10]);
    assert_eq!(interpreted, [8, 15]);
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let drop_glue = legal
        .functions
        .iter()
        .find(|(_, function)| matches!(function.origin, FunctionOrigin::DropGlue { .. }))
        .map(|(function, _)| function)
        .expect("heap descriptor must reference generated drop glue");
    let artifact = native_jit::compile(legal).unwrap();
    let drop_audit = artifact.audit(drop_glue).unwrap();
    assert!(drop_audit.verified);
    assert_eq!(drop_audit.capture_loads, 1);
    assert_eq!(drop_audit.releases, 1);
    let make_adder = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("initializer trapped: {trap:?}"),
    };
    assert_eq!(
        make_adder.disposition(),
        NativeRootDisposition::ImmortalStatic
    );

    let adder = match make_adder.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("make_adder trapped: {trap:?}"),
    };
    assert_eq!(adder.disposition(), NativeRootDisposition::OwnedRcHeap);
    assert_eq!(artifact.runtime_state().live_objects, 1);
    assert_eq!(artifact.runtime_state().live_roots, 1);
    assert_eq!(
        adder.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert_eq!(
        adder.invoke(&[NativeScalar::I64(10)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(15)])
    );
    drop(adder);

    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert_eq!(state.events, interpreter_trace);
}

#[test]
fn jit_packs_and_invokes_a_callable_captured_by_an_outer_closure() {
    let module = lower("make_adder");
    let captured_callable_representations = module
        .closure_planning
        .plans
        .values()
        .flat_map(|plan| plan.captures.iter())
        .filter_map(|capture| {
            module.representations.entries[capture.source_representation]
                .kind
                .callable_signature()
                .map(|_| capture.source_representation)
        })
        .collect::<Vec<_>>();
    assert!(!captured_callable_representations.is_empty());
    for representation in captured_callable_representations {
        assert!(module.functions.values().any(|function| {
            function.instructions.values().any(|instruction| {
                matches!(instruction.operation, Instruction::LoadCapture { capture, .. } if capture > 0)
                    && instruction.results.iter().any(|result| {
                        function.values[*result].representation == representation
                    })
            })
        }), "captured callable load must reconstruct its original representation");
    }
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.name == "main"
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert!(legal.physical_layouts.iter().any(|(_, layout)| {
        layout.fields.windows(2).any(|fields| {
            legal.representations[fields[0].representation]
                .components
                .as_slice()
                == [Loom::lir::types::LirType::FunctionRef]
                && legal.representations[fields[1].representation]
                    .components
                    .as_slice()
                    == [Loom::lir::types::LirType::EnvironmentRef]
        })
    }));
    let artifact = native_jit::compile(legal).unwrap();
    let main = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("main initializer trapped: {trap:?}"),
    };
    let applied = match main.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("outer application trapped: {trap:?}"),
    };
    assert_eq!(
        applied.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(applied);
    drop(main);
    let state = artifact.runtime_state();
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Retain { .. }))
            .count(),
        0,
        "a consumed callable must move without retaining its environment"
    );
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::TransferField { .. }))
            .count(),
        1
    );
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
}

#[test]
fn jit_oom_branches_before_callable_capture_move() {
    let module = lower("make_adder");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.name == "main"
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let main = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("main initializer trapped: {trap:?}"),
    };
    artifact.fail_next_allocation();
    match main.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Trapped(NativeTrapCode::OutOfMemory) => {}
        NativeClosureOutcome::Trapped(trap) => panic!("unexpected trap: {trap:?}"),
        NativeClosureOutcome::Returned(closure) => {
            drop(closure);
            panic!(
                "allocation unexpectedly succeeded: {:?}",
                artifact.runtime_state()
            );
        }
    }
    drop(main);

    let state = artifact.runtime_state();
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::TransferField { .. }))
            .count(),
        0,
        "OOM must branch before the move-store"
    );
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
}

#[test]
fn jit_consumed_callable_is_released_when_outer_allocation_fails() {
    let module = lower("wrap_consume");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.name == "main"
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert!(legal.functions.values().any(|function| {
        function
            .provenance_dataflow
            .instruction_cleanup
            .values()
            .flatten()
            .any(|binding| {
                binding.operands.len() == 1
                    && function.provenance_dataflow.cleanup_plans[binding.plan]
                        .actions
                        .len()
                        == 1
            })
    }));
    let functions = legal.functions.keys().collect::<Vec<_>>();
    let artifact = native_jit::compile(legal).unwrap();
    let main = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("main initializer trapped: {trap:?}"),
    };

    let partially_applied = match main.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("partial application trapped: {trap:?}"),
    };
    // During the second application, the first allocation publishes the inner
    // callable. The second is the outer environment that would consume it.
    artifact.fail_allocation_after(1);
    let outcome = partially_applied.invoke(&[NativeScalar::I64(3)]).unwrap();
    assert!(
        matches!(
            outcome,
            ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory)
        ),
        "unexpected outcome {outcome:?}: {:?}",
        artifact.runtime_state(),
    );

    let state = artifact.runtime_state();
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::TransferField { .. }))
            .count(),
        0,
        "OOM must occur before ownership transfer"
    );
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Release { .. }))
            .count(),
        1,
        "the callee owns and must release the consumed inner callable"
    );
    assert!(
        artifact
            .runtime_state()
            .events
            .iter()
            .any(|event| matches!(event, NormalizedOwnershipEvent::Free { .. }))
    );
    assert_eq!(
        state.live_objects, 1,
        "only the partial-application root remains"
    );
    assert_eq!(state.live_roots, 1);
    assert!(
        functions
            .into_iter()
            .filter_map(|function| artifact.audit(function))
            .any(|audit| {
                audit.cleanup_releases == 1
                    && audit.max_cleanup_operands == 1
                    && audit.cold_cleanup_blocks == 1
            })
    );
    drop(partially_applied);
    drop(main);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_shared_callable_retains_wrapper_alias_and_preserves_original() {
    let module = lower("wrap_shared");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.name == "main"
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let functions = legal.functions.keys().collect::<Vec<_>>();
    let artifact = native_jit::compile(legal).unwrap();
    let main = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("main initializer trapped: {trap:?}"),
    };
    let partially_applied = match main.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("partial application trapped: {trap:?}"),
    };

    assert_eq!(
        partially_applied.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(16)])
    );
    let state = artifact.runtime_state();
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Retain { .. }))
            .count(),
        1,
        "the stored alias must own one retained reference"
    );
    assert!(
        functions
            .into_iter()
            .filter_map(|function| artifact.audit(function))
            .any(|audit| audit.retains == 1)
    );
    assert_eq!(
        state.live_objects, 1,
        "the partial-application root remains live"
    );
    assert_eq!(state.live_roots, 1);
    drop(partially_applied);
    drop(main);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_two_shared_wrappers_create_two_independent_alias_obligations() {
    let module = lower("wrap_shared_twice");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.name == "main"
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let main = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("main initializer trapped: {trap:?}"),
    };
    let partially_applied = match main.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("partial application trapped: {trap:?}"),
    };
    let before = artifact.runtime_state();

    assert_eq!(
        partially_applied.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(24)])
    );
    let state = artifact.runtime_state();
    let retained_objects = state.events[before.events.len()..]
        .iter()
        .filter_map(|event| match event {
            NormalizedOwnershipEvent::Retain { object } => Some(*object),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        retained_objects.len(),
        2,
        "unexpected ownership trace: {:?}",
        state.events
    );
    assert_eq!(retained_objects[0], retained_objects[1]);
    assert_eq!(
        state.events[before.events.len()..]
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    NormalizedOwnershipEvent::TransferField { child, .. }
                        if *child == retained_objects[0]
                )
            })
            .count(),
        3,
        "the original owner plus two retained aliases must transfer independently"
    );
    assert_eq!(state.live_objects, 1, "the original callable root survives");
    drop(partially_applied);
    drop(main);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn ownership_legalizer_rejects_unplanned_edge_retain_and_preserves_block_wide_retain() {
    let module = lower("wrap_shared");
    let target = module.selected_target.clone();
    let boolean_representation = module.representations.builtins.boolean;
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let function_id = legal
        .functions
        .iter()
        .find_map(|(function_id, function)| {
            function
                .instructions
                .iter()
                .any(|(_, instruction)| {
                    matches!(instruction.operation, BackendInstruction::Retain { .. })
                })
                .then_some(function_id)
        })
        .expect("fixture has a retaining closure helper");
    let function = &mut legal.functions[function_id];
    let entry = function.entry_block.unwrap();
    let retain = function
        .instructions
        .iter()
        .find_map(|(instruction, data)| {
            matches!(data.operation, BackendInstruction::Retain { .. }).then_some(instruction)
        })
        .unwrap();
    let retained = function.instructions[retain].results[0];
    let scalar = function.blocks[entry]
        .params
        .iter()
        .copied()
        .find(|value| {
            matches!(
                function.values[*value].kind,
                Loom::lir::backend_legal::BackendValueKind::Scalar(Loom::lir::types::LirType::I64)
            )
        })
        .expect("closure helper has an i64 user parameter");
    let (zero_instruction, zero) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 0 }, scalar);
    let condition_instruction =
        Loom::lir::ids::BackendInstId::from_u32(function.instructions.len() as u32);
    let condition = function.values.push(BackendValueData {
        representation: boolean_representation,
        kind: Loom::lir::backend_legal::BackendValueKind::Scalar(Loom::lir::types::LirType::Bool),
        ownership: Loom::lir::function::ValueOwnership::Trivial,
        ownership_atom: Default::default(),
        definition: BackendValueDefinition::InstructionResult {
            instruction: condition_instruction,
            index: 0,
        },
        provenance: function.provenance.clone(),
    });
    let actual_condition = function.instructions.push(BackendInstructionData {
        operation: BackendInstruction::ICmp {
            cond: IntCondition::Eq,
            lhs: scalar,
            rhs: zero,
        },
        results: smallvec::smallvec![condition],
        provenance: function.provenance.clone(),
    });
    assert_eq!(condition_instruction, actual_condition);

    let then_block = function.blocks.push(BackendBlock {
        origin: Loom::lir::backend_legal::BackendBlockOrigin::Semantic,
        params: smallvec::smallvec![],
        instructions: vec![],
        terminator: Some(BackendTerminator::Unreachable),
    });
    let retained_parameter = function.values.push(BackendValueData {
        representation: function.values[retained].representation,
        kind: function.values[retained].kind,
        ownership: function.values[retained].ownership,
        ownership_atom: function.values[retained].ownership_atom,
        definition: BackendValueDefinition::BlockParameter {
            block: then_block,
            index: 0,
        },
        provenance: function.values[retained].provenance.clone(),
    });
    function.blocks[then_block].params.push(retained_parameter);
    let else_block = function.blocks.push(BackendBlock {
        origin: Loom::lir::backend_legal::BackendBlockOrigin::Semantic,
        params: smallvec::smallvec![],
        instructions: vec![],
        terminator: Some(BackendTerminator::Unreachable),
    });
    function.blocks[entry].instructions = vec![zero_instruction, condition_instruction, retain];
    function.blocks[entry].terminator = Some(BackendTerminator::Branch {
        condition,
        then_target: then_block,
        then_args: smallvec::smallvec![retained],
        else_target: else_block,
        else_args: smallvec::smallvec![],
    });

    let old_block_count = function.blocks.len();
    let error = legalize_backend_ownership_cfg(&mut legal).unwrap_err();
    assert!(matches!(
        error,
        Loom::compiler::storage_legalizer::LegalizationError::UnclassifiedRetainPlacement {
            block,
            retain: instruction,
        } if block == entry && instruction == retain
    ));
    let function = &legal.functions[function_id];
    assert_eq!(function.blocks.len(), old_block_count);
    assert!(function.blocks[entry].instructions.contains(&retain));

    let function = &mut legal.functions[function_id];
    let (divide_instruction, _) = append_backend_instruction(
        function,
        BackendInstruction::IDiv {
            lhs: scalar,
            rhs: zero,
        },
        scalar,
    );
    function.blocks[entry].instructions.push(divide_instruction);
    legalize_backend_ownership_cfg(&mut legal).unwrap();
    let cleanup = legal.functions[function_id]
        .provenance_dataflow
        .instruction_cleanup[divide_instruction]
        .as_ref()
        .expect("the source failure cleanup owns the retained value");
    assert!(cleanup.operands.contains(&retained));
    assert!(
        legal.functions[function_id].blocks[entry]
            .instructions
            .contains(&retain)
    );

    let function = &mut legal.functions[function_id];
    let else_parameter = function.values.push(BackendValueData {
        representation: function.values[retained].representation,
        kind: function.values[retained].kind,
        ownership: function.values[retained].ownership,
        ownership_atom: function.values[retained].ownership_atom,
        definition: BackendValueDefinition::BlockParameter {
            block: else_block,
            index: 0,
        },
        provenance: function.values[retained].provenance.clone(),
    });
    function.blocks[else_block].params.push(else_parameter);
    let Some(BackendTerminator::Branch { else_args, .. }) =
        function.blocks[entry].terminator.as_mut()
    else {
        panic!("entry block lost its conditional branch")
    };
    else_args.push(retained);

    legalize_backend_ownership_cfg(&mut legal).unwrap();
    let first_dataflow = legal.functions[function_id].provenance_dataflow.clone();
    legalize_backend_ownership_cfg(&mut legal).unwrap();
    let function = &legal.functions[function_id];
    assert_eq!(function.blocks.len(), old_block_count);
    assert!(function.blocks[entry].instructions.contains(&retain));
    assert_eq!(function.provenance_dataflow, first_dataflow);
}

#[test]
fn jit_make_adder_isolates_environments_and_reports_oom_through_status() {
    let module = lower("heap_make_adder");
    let initializer = module
        .functions
        .iter()
        .find(|(_, function)| {
            matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty()
        })
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let make_adder = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("initializer trapped: {trap:?}"),
    };
    let make = |value| match make_adder
        .invoke_closure(&[NativeScalar::I64(value)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("make_adder trapped: {trap:?}"),
    };
    let add_two = make(2);
    let add_seven = make(7);
    assert_eq!(artifact.runtime_state().live_objects, 2);
    assert_eq!(
        add_two.invoke(&[NativeScalar::I64(10)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(12)])
    );
    assert_eq!(
        add_seven.invoke(&[NativeScalar::I64(10)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(17)])
    );
    drop(add_two);
    drop(add_seven);
    assert_eq!(artifact.runtime_state().live_objects, 0);

    artifact.fail_next_allocation();
    assert!(matches!(
        make_adder.invoke_closure(&[NativeScalar::I64(99)]).unwrap(),
        NativeClosureOutcome::Trapped(NativeTrapCode::OutOfMemory)
    ));
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);

    let recovered = make(1);
    assert_eq!(
        recovered.invoke(&[NativeScalar::I64(4)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(5)])
    );
    drop(recovered);
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
}

#[test]
fn jit_propagates_trap_status_through_call_static() {
    let module = lower("native_static_trap");
    let (entry, _) = callable_entry(&module);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let trap_callee = legal
        .functions
        .iter()
        .find(|(_, function)| {
            function.instructions.iter().any(|(_, instruction)| {
                matches!(instruction.operation, BackendInstruction::IDiv { .. })
            })
        })
        .map(|(function, _)| function)
        .unwrap();
    assert_ne!(entry, trap_callee);

    let provenance = legal.functions[entry].provenance.clone();
    let block = legal.functions[entry].entry_block.unwrap();
    let args = legal.functions[entry].blocks[block].params.clone();
    let scalar_parameter = args[1];
    let representation = legal.functions[entry].values[scalar_parameter].representation;
    let kind = legal.functions[entry].values[scalar_parameter].kind;
    let function = &mut legal.functions[entry];
    let instruction = Loom::lir::ids::BackendInstId::from_u32(function.instructions.len() as u32);
    let result = function.values.push(BackendValueData {
        representation,
        kind,
        ownership: Loom::lir::function::ValueOwnership::Trivial,
        ownership_atom: Default::default(),
        definition: BackendValueDefinition::InstructionResult {
            instruction,
            index: 0,
        },
        provenance: provenance.clone(),
    });
    let actual = function.instructions.push(BackendInstructionData {
        operation: BackendInstruction::CallStatic {
            function: trap_callee,
            args,
        },
        results: smallvec::smallvec![result],
        provenance,
    });
    assert_eq!(instruction, actual);
    function.blocks[block].instructions.insert(0, instruction);

    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(artifact.audit(entry).unwrap().static_calls, 1);
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(9)]).unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
}

#[test]
fn jit_propagates_trap_status_through_recursive_call_static() {
    let module = lower("native_sum_case");
    let (entry, _) = callable_entry(&module);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let function = &mut legal.functions[entry];
    let entry_block = function.entry_block.unwrap();
    let mut entry_instructions = function.blocks[entry_block].instructions.clone();
    let environment = function.blocks[entry_block].params[0];
    let counter = function.blocks[entry_block].params[1];
    let boolean = function
        .instructions
        .iter()
        .find_map(|(_, instruction)| {
            matches!(instruction.operation, BackendInstruction::ICmp { .. })
                .then_some(instruction.results[0])
        })
        .unwrap();

    let (entry_zero_inst, entry_zero) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 0 }, counter);
    let (comparison_inst, is_base) = append_backend_instruction(
        function,
        BackendInstruction::ICmp {
            cond: IntCondition::Eq,
            lhs: counter,
            rhs: entry_zero,
        },
        boolean,
    );
    let (base_one_inst, base_one) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 1 }, counter);
    let (base_zero_inst, base_zero) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 0 }, counter);
    let (divide_inst, divided) = append_backend_instruction(
        function,
        BackendInstruction::IDiv {
            lhs: base_one,
            rhs: base_zero,
        },
        counter,
    );
    let (step_one_inst, step_one) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 1 }, counter);
    let (decrement_inst, decremented) = append_backend_instruction(
        function,
        BackendInstruction::ISub {
            lhs: counter,
            rhs: step_one,
        },
        counter,
    );
    let (recursive_call_inst, recursive_result) = append_backend_instruction(
        function,
        BackendInstruction::CallStatic {
            function: entry,
            args: smallvec::smallvec![environment, decremented],
        },
        counter,
    );

    let base_block = function.blocks.push(BackendBlock {
        origin: Loom::lir::backend_legal::BackendBlockOrigin::Semantic,
        params: smallvec::smallvec![],
        instructions: vec![base_one_inst, base_zero_inst, divide_inst],
        terminator: Some(BackendTerminator::Return {
            values: smallvec::smallvec![divided],
        }),
    });
    let recursive_block = function.blocks.push(BackendBlock {
        origin: Loom::lir::backend_legal::BackendBlockOrigin::Semantic,
        params: smallvec::smallvec![],
        instructions: vec![step_one_inst, decrement_inst, recursive_call_inst],
        terminator: Some(BackendTerminator::Return {
            values: smallvec::smallvec![recursive_result],
        }),
    });
    entry_instructions.extend([entry_zero_inst, comparison_inst]);
    function.blocks[entry_block].instructions = entry_instructions;
    function.blocks[entry_block].terminator = Some(BackendTerminator::Branch {
        condition: is_base,
        then_target: base_block,
        then_args: smallvec::smallvec![],
        else_target: recursive_block,
        else_args: smallvec::smallvec![],
    });
    refresh_backend_provenance(&mut legal).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(artifact.audit(entry).unwrap().static_calls, 1);
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(4)]).unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
}

#[test]
fn jit_signed_comparison_matches_interpreter() {
    let (artifact, entry) = differential(
        "native_less_than",
        &[vec![-1], vec![0], vec![7]],
        &[1, 0, 0],
    );
    assert!(artifact.clif(entry).unwrap().contains("icmp slt"));
}

#[test]
fn jit_apply_immediately_uses_one_fixed_stack_environment() {
    let (module, caller) = lower_apply_immediately(false);
    let mut interpreter = Interpreter::new(&module);
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(5)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(8)]
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert!(legal.descriptors.is_empty());
    let helper = legal
        .functions
        .iter()
        .find(|(_, function)| {
            function.calling_convention == Loom::lir::function::LirCallingConvention::ClosureEntry
        })
        .map(|(function, _)| function)
        .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    for capture in [5_i64, 11, -4] {
        assert_eq!(
            artifact
                .invoke(caller, &[NativeScalar::I64(capture)])
                .unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(capture + 3)])
        );
    }
    let caller_audit = artifact.audit(caller).unwrap();
    assert_eq!(caller_audit.fixed_environment_slots, 1);
    assert_eq!(caller_audit.stack_environment_begins, 1);
    assert_eq!(caller_audit.capture_stores, 1);
    assert_eq!(caller_audit.stack_environment_publications, 1);
    assert_eq!(caller_audit.indirect_calls, 1);
    assert_eq!(caller_audit.stack_environment_ends, 1);
    assert_eq!(caller_audit.trap_cleanup_ends, 1);
    assert_eq!(artifact.audit(helper).unwrap().capture_loads, 1);
}

#[test]
fn trapping_stack_closure_cleans_up_before_status_propagation() {
    let (module, caller) = lower_apply_immediately(true);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let sentinel = NativeScalar::I64(0x1234_5678_7654_3210);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(caller, &[NativeScalar::I64(5)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
    assert_eq!(output, [sentinel]);
    let audit = artifact.audit(caller).unwrap();
    assert_eq!(audit.stack_environment_ends, 1);
    assert_eq!(audit.trap_cleanup_ends, 1);
}

#[test]
fn native_stack_frame_rejects_a_stale_finalized_layout() {
    let (module, caller) = lower_apply_immediately(false);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let frame = legal.frame_plans[caller].as_mut().unwrap();
    let slot = frame
        .slots
        .iter()
        .find_map(|(slot, layout)| layout.map(|_| slot))
        .unwrap();
    frame.slots[slot].as_mut().unwrap().size += 8;
    assert!(matches!(
        native_jit::compile(legal),
        Err(native_jit::NativeJitError::TargetMismatch(_))
    ));
}

#[test]
fn native_indirect_call_rejects_stack_environment_in_a_user_position() {
    let (module, caller) = lower_apply_immediately(false);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let function = &mut legal.functions[caller];
    let call = function
        .instructions
        .iter_mut()
        .find_map(|(_, instruction)| match &mut instruction.operation {
            BackendInstruction::CallIndirect { arguments, .. } => Some(arguments),
            _ => None,
        })
        .unwrap();
    call.swap(0, 1);
    assert!(native_jit::compile(legal).is_err());
}

#[test]
fn native_stack_environment_cannot_be_returned_through_the_result_area() {
    let (module, caller) = lower_apply_immediately(false);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let function = &mut legal.functions[caller];
    let published = function
        .instructions
        .iter()
        .find_map(|(_, instruction)| {
            if matches!(
                instruction.operation,
                BackendInstruction::PublishStackEnvironment { .. }
            ) {
                Some(instruction.results[0])
            } else {
                None
            }
        })
        .unwrap();
    let block = function.entry_block.unwrap();
    function.blocks[block].terminator = Some(BackendTerminator::Return {
        values: smallvec::smallvec![published],
    });
    assert!(native_jit::compile(legal).is_err());
}

#[test]
fn native_stack_closure_rejects_nonborrowed_hidden_environment_effect() {
    let (module, _) = lower_apply_immediately(false);
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let helper = legal
        .functions
        .iter()
        .find(|(_, function)| {
            function.calling_convention == Loom::lir::function::LirCallingConvention::ClosureEntry
        })
        .map(|(function, _)| function)
        .unwrap();
    let hidden = legal.functions[helper]
        .physical_abi
        .params
        .iter_mut()
        .find(|parameter| parameter.role == Loom::lir::types::AbiParameterRole::HiddenEnvironment)
        .unwrap();
    hidden.ownership = Loom::lir::types::ParameterOwnership::Consumed;
    assert!(native_jit::compile(legal).is_err());
}

#[test]
fn native_stack_environment_uses_finalized_offsets_for_multiple_captures() {
    let (module, caller) = lower_apply_two_captures();
    let mut interpreter = Interpreter::new(&module);
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(5), RuntimeValue::I64(7)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(12)]
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let frame = legal.frame_plans[caller].as_ref().unwrap();
    let planned = frame.slots.iter().find_map(|(_, layout)| *layout).unwrap();
    let layout = &legal.physical_layouts[planned.layout];
    assert_eq!(layout.payload_size, 16);
    assert_eq!(layout.payload_alignment, 8);
    assert_eq!(
        layout
            .fields
            .iter()
            .map(|field| field.offset)
            .collect::<Vec<_>>(),
        [0, 8]
    );
    let helper = legal
        .functions
        .iter()
        .find(|(_, function)| {
            function.calling_convention == Loom::lir::function::LirCallingConvention::ClosureEntry
        })
        .map(|(function, _)| function)
        .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact
            .invoke(caller, &[NativeScalar::I64(5), NativeScalar::I64(7)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(12)])
    );
    assert_eq!(artifact.audit(caller).unwrap().capture_stores, 2);
    assert_eq!(artifact.audit(helper).unwrap().capture_loads, 2);
}
