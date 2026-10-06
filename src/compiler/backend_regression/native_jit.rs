use Loom::codegen::native_jit::{
    self, ExecutionOutcome, NativeArgument, NativeClosureOutcome, NativeRootDisposition,
    NativeScalar, NativeTrapCode, NormalizedOwnershipEvent,
};
use Loom::compiler::categorical_egraph::CategoricalEGraphConfig;
use Loom::compiler::dictionary::{
    DictionaryCleanupAction, DictionaryLayout, DictionaryMemoryGuarantee,
    DictionaryMethodEnvironmentOwnership, DictionaryMethodMapping, MaterializedStaticDictionary,
    MaterializedStaticDictionaryMethod, StackDictionaryCleanupPlan,
};
use Loom::compiler::linker::Linker;
use Loom::compiler::pipeline::{BackendRegressionPipeline as CompilerPipeline, CompilationSession};
use Loom::compiler::representation_classifier::RepresentationClassifier;
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::compiler::storage_legalizer::{
    legalize_backend_ownership_cfg, legalize_storage, refresh_backend_provenance,
    validate_backend_ownership_cfg,
};
use Loom::lir::backend_legal::{
    BackendBlock, BackendInstruction, BackendInstructionData, BackendLegalFunction,
    BackendOwnershipBinding, BackendTerminator, BackendValueData, BackendValueDefinition,
};
use Loom::lir::builder::LirFunctionBuilder;
use Loom::lir::function::{FunctionOrigin, ValueDefinition};
use Loom::lir::function::{LirFunction, NativeEnvironmentOrigin, ValueOwnership};
use Loom::lir::ids::StackDictionarySlot;
use Loom::lir::inst::{Instruction, IntCondition};
use Loom::lir::interpreter::{Interpreter, OwnershipEvent, RuntimeValue};
use Loom::lir::module::LirModule;
use Loom::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature, LirType,
    ParameterOwnership, ResultOwnership,
};
use Loom::lir::validated::OwnershipValidatedLirModule;
use Loom::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
use Loom::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention, SemanticObject};
use Loom::pcg::ids::{BoundId, DefId, DictionarySchemaId, StructureId};
use Loom::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::pcg::primitive::PrimitiveId;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

fn managed_dictionary_representation(
    module: &LirModule,
    schema: DictionarySchemaId,
) -> Loom::compiler::lowering_plan::RepresentationId {
    module
        .representations
        .dictionary_representation(schema, Loom::lir::module::OwnershipClass::Managed)
        .expect("fixture must install the exact managed dictionary representation")
}

fn borrowed_dictionary_representation(
    module: &LirModule,
    schema: DictionarySchemaId,
) -> Loom::compiler::lowering_plan::RepresentationId {
    module
        .representations
        .dictionary_representation(
            schema,
            Loom::lir::module::OwnershipClass::BorrowableReference,
        )
        .expect("fixture must install the exact borrowed dictionary representation")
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

fn lower(case: &str) -> Loom::lir::LirModule {
    let path = format!("tests/fixtures/lir/{case}.loom");
    Linker::new().link(&path).unwrap()
}

fn assert_stale_native_cleanup_authority_rejected(
    module: Loom::lir::backend_legal::BackendLegalLirModule,
) {
    let error = match native_jit::compile(module) {
        Ok(_) => panic!("post-sealing backend mutation must not compile"),
        Err(error) => error,
    };
    assert!(
        matches!(error, native_jit::NativeJitError::TargetMismatch(ref detail) if detail.contains("lacks exact cleanup/status authority")),
        "unexpected stale-authority diagnostic: {error}"
    );
}

fn lower_fixture(mut module: MonoCatModule, structures: StructureGraph) -> Loom::lir::LirModule {
    authorize_hand_authored_captures(&mut module);
    for definition in module.definitions.values() {
        if module
            .node_signatures
            .get(definition.root)
            .and_then(Option::as_ref)
            .is_none()
        {
            module.node_signatures[definition.root] = definition.signature.clone();
        }
    }
    let monomorphized =
        Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(module, structures);
    let erased =
        Loom::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .unwrap();
    let typed = Loom::compiler::semantic_signature::validate_existing(erased).unwrap();
    let materialized =
        Loom::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized = Loom::compiler::categorical_egraph::optimize_categorical_module_for_target(
        materialized,
        Loom::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &Loom::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    let signed =
        Loom::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();
    SSALowerer::lower(classified).unwrap()
}

/// Explicit integration-fixture boundary. Production source graphs receive
/// this authority from categorical elaboration.
fn authorize_hand_authored_captures(module: &mut MonoCatModule) {
    for (site, node) in module.graph.nodes.iter() {
        let MonoCatNode::CatCurry { captures, .. } = node else {
            continue;
        };
        for (ordinal, binder) in captures.iter().copied().enumerate() {
            module
                .capture_source_authorities
                .entry((site, binder))
                .or_insert(CaptureSourceAuthority::LocalLexicalBinder {
                    lexical_ordinal: u32::try_from(ordinal).unwrap(),
                });
        }
    }
}

fn scalar_entry(
    module: &Loom::lir::LirModule,
    cases: &[Vec<i64>],
) -> (Loom::lir::ids::LirFunctionId, Vec<i64>) {
    let (entry, environment) = callable_entry(module);
    let mut interpreter = Interpreter::validate(module).unwrap();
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
    let mut interpreter = Interpreter::validate(module).unwrap();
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

#[cfg(feature = "categorical-egraph-pilot")]
fn categorical_egraph_differential_fixture(
    optimize: bool,
    budget: Option<u32>,
) -> (
    Loom::lir::LirModule,
    Vec<(DefId, Loom::lir::ids::LirFunctionId, i64)>,
) {
    use Loom::compiler::categorical_egraph::{
        CategoricalEGraphConfig, interpret_mono_cat_region, optimize_categorical_module_for_target,
    };

    let mut structures = StructureGraph::new();
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let pair = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![i64_structure, i64_structure],
    });
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let binary_signature = ConcreteMorphismSignature {
        source: pair,
        target: i64_structure,
    };
    let pair_signature = ConcreteMorphismSignature {
        source: pair,
        target: pair,
    };
    let projection_signature = ConcreteMorphismSignature {
        source: pair,
        target: i64_structure,
    };

    let add = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let multiply = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64MulWrapping,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let subtract = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64SubWrapping,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    for primitive in [add, multiply, subtract] {
        module.node_signatures[primitive] = Some(binary_signature.clone());
    }

    let specifications = [
        ("select_add", add, multiply, true, 12_i64),
        ("select_multiply", add, multiply, false, 35_i64),
        ("select_subtract", subtract, add, true, -2_i64),
    ];
    let mut expected = Vec::new();
    for (name, left, right, select_left, result) in specifications {
        let fanout = module.graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[fanout] = Some(pair_signature.clone());
        let projection = module.graph.add_node(
            if select_left {
                MonoCatNode::CatFst
            } else {
                MonoCatNode::CatSnd
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[projection] = Some(projection_signature.clone());
        let root = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: projection,
                inner: fanout,
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[root] = Some(binary_signature.clone());
        let definition = module.definitions.push(MonoCatDefinition {
            name: name.into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root,
            signature: Some(binary_signature.clone()),
            provenance: SourceAnchor::Synthetic,
        });
        expected.push((definition, result));
    }

    let selected_target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    for (definition, result) in &expected {
        assert_eq!(
            interpret_mono_cat_region(
                &module,
                module.definitions[*definition].root,
                Loom::egraph::typed_pilot::PilotValue::Pair(
                    Box::new(Loom::egraph::typed_pilot::PilotValue::I64(5)),
                    Box::new(Loom::egraph::typed_pilot::PilotValue::I64(7)),
                ),
                &selected_target,
            )
            .unwrap(),
            Loom::egraph::typed_pilot::PilotValue::I64(*result)
        );
    }

    let config = CategoricalEGraphConfig {
        enabled: optimize,
        limits: Loom::egraph::typed_pilot::SaturationLimits::default(),
        ..CategoricalEGraphConfig::default()
    };
    #[cfg(feature = "matroid-selection-pilot")]
    let config = {
        let mut config = config;
        config.matroid_optimization_budget = budget;
        config
    };
    #[cfg(not(feature = "matroid-selection-pilot"))]
    let _ = budget;
    let monomorphized =
        Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(module, structures);
    let erased =
        Loom::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .unwrap();
    let typed = Loom::compiler::semantic_signature::validate_existing(erased).unwrap();
    let materialized =
        Loom::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized =
        optimize_categorical_module_for_target(materialized, selected_target, &config).unwrap();
    if optimize {
        for (definition, _) in &expected {
            let report = optimized.optimization_reports().functions()[*definition]
                .as_ref()
                .unwrap();
            assert!(report.regions.iter().any(|region| {
                region.fallback.is_none() && region.optimized_nodes < region.original_nodes
            }));
        }
    }
    for (definition, result) in &expected {
        assert_eq!(
            interpret_mono_cat_region(
                optimized.module(),
                optimized.module().definitions[*definition].root,
                Loom::egraph::typed_pilot::PilotValue::Pair(
                    Box::new(Loom::egraph::typed_pilot::PilotValue::I64(5)),
                    Box::new(Loom::egraph::typed_pilot::PilotValue::I64(7)),
                ),
                optimized.selected_target(),
            )
            .unwrap(),
            Loom::egraph::typed_pilot::PilotValue::I64(*result)
        );
    }
    let signed =
        Loom::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .unwrap();
    let lir = SSALowerer::lower(RepresentationClassifier::classify(signed).unwrap()).unwrap();
    let functions = expected
        .into_iter()
        .map(|(definition, result)| {
            let function = lir
                .functions
                .iter()
                .find_map(|(function, data)| {
                    (data.source_def_id() == Some(definition)).then_some(function)
                })
                .unwrap();
            (definition, function, result)
        })
        .collect();
    (lir, functions)
}

#[cfg(feature = "categorical-egraph-pilot")]
#[test]
fn categorical_egraph_live_regions_match_interpreter_and_native_jit() {
    let (original, original_functions) = categorical_egraph_differential_fixture(false, None);
    let (optimized, optimized_functions) = categorical_egraph_differential_fixture(true, None);

    for ((definition, original_function, expected), (_, optimized_function, _)) in
        original_functions.iter().zip(&optimized_functions)
    {
        let original_instruction_count = original.functions[*original_function].instructions.len();
        let optimized_instruction_count =
            optimized.functions[*optimized_function].instructions.len();
        assert!(
            optimized_instruction_count < original_instruction_count,
            "definition {definition:?} did not reduce LIR cost"
        );

        let arguments = [RuntimeValue::I64(5), RuntimeValue::I64(7)];
        let mut original_interpreter = Interpreter::validate(&original).unwrap();
        let mut optimized_interpreter = Interpreter::validate(&optimized).unwrap();
        let original_result = original_interpreter
            .call(*original_function, &arguments)
            .unwrap();
        let optimized_result = optimized_interpreter
            .call(*optimized_function, &arguments)
            .unwrap();
        assert_eq!(original_result.as_slice(), &[RuntimeValue::I64(*expected)]);
        assert_eq!(optimized_result, original_result);
        assert_eq!(
            optimized_interpreter.ownership_events,
            original_interpreter.ownership_events
        );
        original_interpreter.finish().unwrap();
        optimized_interpreter.finish().unwrap();
    }

    let original_target = original.selected_target.clone();
    let optimized_target = optimized.selected_target.clone();
    let original_artifact = native_jit::compile(
        legalize_storage(
            OwnershipValidatedLirModule::validate(original).unwrap(),
            &original_target,
        )
        .unwrap(),
    )
    .unwrap();
    let optimized_artifact = native_jit::compile(
        legalize_storage(
            OwnershipValidatedLirModule::validate(optimized).unwrap(),
            &optimized_target,
        )
        .unwrap(),
    )
    .unwrap();
    for ((_, original_function, expected), (_, optimized_function, _)) in
        original_functions.iter().zip(&optimized_functions)
    {
        assert!(
            original_artifact
                .audit(*original_function)
                .unwrap()
                .native_code_bytes
                > 0
        );
        assert!(
            optimized_artifact
                .audit(*optimized_function)
                .unwrap()
                .native_code_bytes
                > 0
        );
        let arguments = [NativeScalar::I64(5), NativeScalar::I64(7)];
        let original_result = original_artifact
            .invoke(*original_function, &arguments)
            .unwrap();
        let optimized_result = optimized_artifact
            .invoke(*optimized_function, &arguments)
            .unwrap();
        assert_eq!(
            original_result,
            ExecutionOutcome::Returned(vec![NativeScalar::I64(*expected)])
        );
        assert_eq!(optimized_result, original_result);
    }
}

#[cfg(feature = "matroid-selection-pilot")]
#[test]
fn matroid_budgeted_module_preserves_cat_lir_and_jit_behavior() {
    let (original, original_functions) = categorical_egraph_differential_fixture(false, None);
    let (budgeted, budgeted_functions) = categorical_egraph_differential_fixture(true, Some(2));
    assert_eq!(original_functions.len(), budgeted_functions.len());
    assert_eq!(
        original_functions
            .iter()
            .zip(&budgeted_functions)
            .filter(|((_, original_function, _), (_, budgeted_function, _))| {
                budgeted.functions[*budgeted_function].instructions.len()
                    < original.functions[*original_function].instructions.len()
            })
            .count(),
        2
    );

    for ((_, original_function, expected), (_, budgeted_function, _)) in
        original_functions.iter().zip(&budgeted_functions)
    {
        let arguments = [RuntimeValue::I64(5), RuntimeValue::I64(7)];
        let mut original_interpreter = Interpreter::validate(&original).unwrap();
        let mut budgeted_interpreter = Interpreter::validate(&budgeted).unwrap();
        let original_result = original_interpreter
            .call(*original_function, &arguments)
            .unwrap();
        let budgeted_result = budgeted_interpreter
            .call(*budgeted_function, &arguments)
            .unwrap();
        assert_eq!(original_result.as_slice(), &[RuntimeValue::I64(*expected)]);
        assert_eq!(budgeted_result, original_result);
        assert_eq!(
            budgeted_interpreter.ownership_events,
            original_interpreter.ownership_events
        );
        original_interpreter.finish().unwrap();
        budgeted_interpreter.finish().unwrap();
    }

    let original_target = original.selected_target.clone();
    let budgeted_target = budgeted.selected_target.clone();
    let original_artifact = native_jit::compile(
        legalize_storage(
            OwnershipValidatedLirModule::validate(original).unwrap(),
            &original_target,
        )
        .unwrap(),
    )
    .unwrap();
    let budgeted_artifact = native_jit::compile(
        legalize_storage(
            OwnershipValidatedLirModule::validate(budgeted).unwrap(),
            &budgeted_target,
        )
        .unwrap(),
    )
    .unwrap();
    for ((_, original_function, expected), (_, budgeted_function, _)) in
        original_functions.iter().zip(&budgeted_functions)
    {
        let arguments = [NativeScalar::I64(5), NativeScalar::I64(7)];
        let original_result = original_artifact
            .invoke(*original_function, &arguments)
            .unwrap();
        let budgeted_result = budgeted_artifact
            .invoke(*budgeted_function, &arguments)
            .unwrap();
        assert_eq!(
            original_result,
            ExecutionOutcome::Returned(vec![NativeScalar::I64(*expected)])
        );
        assert_eq!(budgeted_result, original_result);
    }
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
    let mut interpreter = Interpreter::validate(module).unwrap();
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
                normalized.push(NormalizedOwnershipEvent::Allocate {
                    object: 0,
                    payload: Loom::lir::backend_legal::RcPayloadLayout::Closure(layout),
                });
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

fn compile_exact_integer_instruction(
    operation: fn(Loom::lir::ids::ValueId, Loom::lir::ids::ValueId) -> Instruction,
    constant: i64,
) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
    let mut module = LirModule::new();
    let representation = module.representations.builtins.machine_i64;
    let provenance = SourceAnchor::default();
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "exact_integer_instruction".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::I64,
                representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let parameter =
        builder.append_block_parameter(entry, representation, LirType::I64, provenance.clone());
    let constant = builder.append_instruction(
        entry,
        Instruction::IConst { value: constant },
        &[representation],
        &[LirType::I64],
        provenance.clone(),
    )[0];
    let result = builder.append_instruction(
        entry,
        operation(parameter, constant),
        &[representation],
        &[LirType::I64],
        provenance.clone(),
    )[0];
    builder
        .terminate(
            entry,
            Loom::lir::inst::Terminator::Return {
                values: smallvec::smallvec![result],
            },
            provenance,
        )
        .unwrap();
    builder.finish().unwrap();
    let function = module.functions.push(function);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    (native_jit::compile(legal).unwrap(), function)
}

#[test]
fn canonical_native_compilation_accepts_representative_source_fixtures() {
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    let session = CompilationSession::new(
        target.clone(),
        CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    );
    let pipeline = CompilerPipeline::new(&session);

    for (case, arguments, expected) in [
        ("double_plus_one", vec![4], 9),
        ("iterate_countdown", vec![5], 0),
        ("native_sum_case", vec![0], 10),
    ] {
        let discovery = lower(case);
        let (entry, _) = callable_entry(&discovery);
        let path = format!("tests/fixtures/lir/{case}.loom");
        let program = Linker::new().link_unclassified(&path).unwrap();
        let native = pipeline.compile_jit(program).unwrap();
        assert_eq!(native.selected_target(), &target, "fixture {case}");
        assert_eq!(
            native.optimization_reports().disposition(),
            Loom::compiler::categorical_egraph::EGraphOptimizationDisposition::DisabledPassThrough,
            "fixture {case}"
        );
        let arguments = arguments
            .into_iter()
            .map(NativeScalar::I64)
            .collect::<Vec<_>>();
        assert_eq!(
            native.jit_artifact().invoke(entry, &arguments).unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)]),
            "fixture {case}"
        );
    }

    for case in ["heap_make_adder", "native_division_by_zero"] {
        let path = format!("tests/fixtures/lir/{case}.loom");
        let program = Linker::new().link_unclassified(&path).unwrap();
        let native = pipeline.compile_jit(program).unwrap();
        assert_eq!(native.selected_target(), &target, "fixture {case}");
        if case == "native_division_by_zero" {
            let discovery = lower(case);
            let (entry, _) = callable_entry(&discovery);
            assert_eq!(
                native
                    .jit_artifact()
                    .invoke(entry, &[NativeScalar::I64(7)])
                    .unwrap(),
                ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
            );
        }
    }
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
            primitive: if trapping {
                PrimitiveId::I64DivChecked
            } else {
                PrimitiveId::I64AddWrapping
            },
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
    let lir = lower_fixture(module, structures);
    let caller = lir
        .functions
        .iter()
        .find(|(_, function)| function.source_def_id() == Some(caller_definition))
        .map(|(function, _)| function)
        .unwrap();
    (lir, caller)
}

fn lower_borrowed_callable_joins() -> (
    Loom::lir::LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    let mut structures = StructureGraph::new();
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, i64_structure],
    });
    let closure_and_two_i64 = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, i64_structure, i64_structure,],
    });
    let closure_and_closure = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, closure_structure],
    });
    let two_closures_and_i64 = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, closure_structure, i64_structure],
    });
    let eight_closures = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure; 8],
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
    let argument_y = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let add_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: captured_x,
            right: argument_y,
        },
        SourceAnchor::default(),
    );
    let add = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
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
        name: "borrowed_join.adder".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let adder_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[helper] = Some(adder_signature);
    module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
    let adder_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(adder_signature));

    let factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let factory_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.make_adder".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: i64_structure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let factory_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: adder_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[factory_definition] = Some(factory_signature);
    module.callable_signatures.outputs_by_definition[factory_definition] = Some(adder_object);

    let environment_and_condition = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let argument = module
        .graph
        .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let condition_projection = module
        .graph
        .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let condition_value = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: condition_projection,
            inner: environment_and_condition,
        },
        SourceAnchor::default(),
    );
    let environment_projection = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let environment = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: environment_projection,
            inner: environment_and_condition,
        },
        SourceAnchor::default(),
    );
    let left_projection = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let left = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: left_projection,
            inner: environment,
        },
        SourceAnchor::default(),
    );
    let right_projection = module
        .graph
        .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let right = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: right_projection,
            inner: environment,
        },
        SourceAnchor::default(),
    );
    let zero = module.graph.add_node(
        MonoCatNode::CatConstant("0".into()),
        SourceAnchor::default(),
    );
    let comparison_arguments = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: condition_value,
            right: zero,
        },
        SourceAnchor::default(),
    );
    let equals = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64Eq,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let condition = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: equals,
            inner: comparison_arguments,
        },
        SourceAnchor::default(),
    );
    let selected = module.graph.add_node(
        MonoCatNode::CatIf {
            cond: condition,
            then_branch: left,
            else_branch: right,
        },
        SourceAnchor::default(),
    );
    let selector_root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: selected,
            arguments: smallvec::smallvec![argument],
        },
        SourceAnchor::default(),
    );
    let selector_helper = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.selector".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 2,
        root: selector_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_and_two_i64,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });

    let same_selected = module.graph.add_node(
        MonoCatNode::CatIf {
            cond: condition,
            then_branch: left,
            else_branch: left,
        },
        SourceAnchor::default(),
    );
    let same_selector_root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: same_selected,
            arguments: smallvec::smallvec![argument],
        },
        SourceAnchor::default(),
    );
    let same_selector_helper = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.same_selector".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 2,
        root: same_selector_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_and_two_i64,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let selector_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            i64_object, i64_object,
        ]));
    let selector_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: selector_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    for helper in [selector_helper, same_selector_helper] {
        module.callable_signatures.by_definition[helper] = Some(selector_signature);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
    }
    let selector_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(selector_signature));

    let selector_factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: selector_helper,
            captures: smallvec::smallvec![BoundId::from_u32(0), BoundId::from_u32(1)],
        },
        SourceAnchor::default(),
    );
    let selector_factory_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.make_selector".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 2,
        root: selector_factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_and_closure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let selector_factory_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            adder_object,
            adder_object,
        ]));
    let selector_factory_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: selector_factory_domain,
        codomain: selector_object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[selector_factory_definition] =
        Some(selector_factory_signature);
    module.callable_signatures.outputs_by_definition[selector_factory_definition] =
        Some(selector_object);

    let same_selector_factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: same_selector_helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let same_selector_factory_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.make_same_selector".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: same_selector_factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_structure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let same_selector_factory_signature =
        module.callable_signatures.declare(CallableEntrySignature {
            domain: adder_object,
            codomain: selector_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
    module.callable_signatures.by_definition[same_selector_factory_definition] =
        Some(same_selector_factory_signature);
    module.callable_signatures.outputs_by_definition[same_selector_factory_definition] =
        Some(selector_object);

    let projector_environment = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let projector_capture = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let projector_root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: projector_capture,
            inner: projector_environment,
        },
        SourceAnchor::default(),
    );
    let projector_helper = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.projector".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: projector_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let projector_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: adder_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[projector_helper] = Some(projector_signature);
    module.callable_signatures.outputs_by_definition[projector_helper] = Some(adder_object);
    let projector_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(projector_signature));
    let projector_factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: projector_helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let projector_factory_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.make_projector".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: projector_factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_structure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let projector_factory_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: adder_object,
        codomain: projector_object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[projector_factory_definition] =
        Some(projector_factory_signature);
    module.callable_signatures.outputs_by_definition[projector_factory_definition] =
        Some(projector_object);

    let cleanup_root = module.graph.add_node(
        MonoCatNode::CatConstant("1".into()),
        SourceAnchor::default(),
    );
    let cleanup_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.large_cleanup".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 8,
        root: cleanup_root,
        signature: Some(ConcreteMorphismSignature {
            source: eight_closures,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let cleanup_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(
            smallvec::smallvec![adder_object; 8],
        ));
    let cleanup_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: cleanup_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[cleanup_definition] = Some(cleanup_signature);
    module.callable_signatures.outputs_by_definition[cleanup_definition] = Some(i64_object);

    let loop_root = module.graph.add_node(
        MonoCatNode::CatConstant("0".into()),
        SourceAnchor::default(),
    );
    let loop_definition = module.definitions.push(MonoCatDefinition {
        name: "borrowed_join.loop_owner".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 3,
        root: loop_root,
        signature: Some(ConcreteMorphismSignature {
            source: two_closures_and_i64,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let loop_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            adder_object,
            adder_object,
            i64_object,
        ]));
    let loop_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: loop_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[loop_definition] = Some(loop_signature);
    module.callable_signatures.outputs_by_definition[loop_definition] = Some(i64_object);

    let mut lir = lower_fixture(module, structures);
    let find = |definition| {
        lir.functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(definition))
            .map(|(function, _)| function)
            .unwrap()
    };
    let factory = find(factory_definition);
    let selector_factory = find(selector_factory_definition);
    let same_selector_factory = find(same_selector_factory_definition);
    let projector_factory = find(projector_factory_definition);
    let cleanup = find(cleanup_definition);
    let loop_owner = find(loop_definition);
    let entry = lir.functions[cleanup].entry_block.unwrap();
    let parameters = lir.functions[cleanup].blocks[entry].params.clone();
    let numerator = lir.functions[cleanup].blocks[entry]
        .instructions
        .iter()
        .flat_map(|instruction| {
            lir.functions[cleanup].instructions[*instruction]
                .results
                .iter()
        })
        .copied()
        .find(|value| {
            lir.functions[cleanup].values[*value].lir_type == Loom::lir::types::LirType::I64
        })
        .unwrap();
    lir.functions[cleanup].blocks[entry].terminator = None;
    let mut retained = Vec::new();
    {
        let function = &mut lir.functions[cleanup];
        let mut builder = Loom::lir::builder::LirFunctionBuilder::new(function);
        for parameter in parameters {
            let representation = builder.function().values[parameter].representation;
            let value = builder.append_instruction(
                entry,
                Instruction::Retain { value: parameter },
                &[representation],
                &[Loom::lir::types::LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            retained.push(value);
        }
        let zero = builder.append_instruction(
            entry,
            Instruction::IConst { value: 0 },
            &[builder.function().values[numerator].representation],
            &[Loom::lir::types::LirType::I64],
            SourceAnchor::default(),
        )[0];
        let quotient = builder.append_instruction(
            entry,
            Instruction::IDivChecked {
                lhs: numerator,
                rhs: zero,
            },
            &[builder.function().values[numerator].representation],
            &[Loom::lir::types::LirType::I64],
            SourceAnchor::default(),
        )[0];
        for value in &retained {
            builder.append_instruction(
                entry,
                Instruction::Release { value: *value },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![quotient],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
    }
    for value in retained {
        let representation = lir.functions[cleanup].values[value].representation;
        let atom = lir.functions[cleanup]
            .ownership_provenance
            .create_owned_atom(
                representation,
                Loom::lir::provenance::OwnershipAtomSource::Retain,
            );
        lir.functions[cleanup].values[value].ownership_atom = Some(atom).into();
        lir.functions[cleanup].ownership_provenance.record_bundle(
            smallvec::smallvec![value],
            representation,
            Some(atom),
        );
    }
    let loop_entry = lir.functions[loop_owner].entry_block.unwrap();
    let loop_parameters = lir.functions[loop_owner].blocks[loop_entry].params.clone();
    let callable_a = loop_parameters[0];
    let callable_b = loop_parameters[1];
    let initial_count = loop_parameters[2];
    let zero = lir.functions[loop_owner].blocks[loop_entry]
        .instructions
        .iter()
        .flat_map(|instruction| {
            lir.functions[loop_owner].instructions[*instruction]
                .results
                .iter()
        })
        .copied()
        .find(|value| {
            lir.functions[loop_owner].values[*value].lir_type == Loom::lir::types::LirType::I64
        })
        .unwrap();
    let callable_representation = lir.functions[loop_owner].values[callable_a].representation;
    assert_eq!(
        callable_representation,
        lir.functions[loop_owner].values[callable_b].representation
    );
    let i64_representation = lir.functions[loop_owner].values[initial_count].representation;
    let bool_representation = lir.representations.builtins.boolean;
    lir.functions[loop_owner].blocks[loop_entry].terminator = None;
    let (
        retained_a,
        retained_b,
        header,
        header_a,
        header_b,
        header_count,
        body,
        body_a,
        body_b,
        exit,
        exit_a,
        exit_b,
    );
    {
        let function = &mut lir.functions[loop_owner];
        let mut builder = Loom::lir::builder::LirFunctionBuilder::new(function);
        retained_a = builder.append_instruction(
            loop_entry,
            Instruction::Retain { value: callable_a },
            &[callable_representation],
            &[Loom::lir::types::LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        retained_b = builder.append_instruction(
            loop_entry,
            Instruction::Retain { value: callable_b },
            &[callable_representation],
            &[Loom::lir::types::LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        header = builder.create_block();
        header_a = builder.append_block_parameter(
            header,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        header_b = builder.append_block_parameter(
            header,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        header_count = builder.append_block_parameter(
            header,
            i64_representation,
            Loom::lir::types::LirType::I64,
            SourceAnchor::default(),
        );
        body = builder.create_block();
        body_a = builder.append_block_parameter(
            body,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        body_b = builder.append_block_parameter(
            body,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        let body_count = builder.append_block_parameter(
            body,
            i64_representation,
            Loom::lir::types::LirType::I64,
            SourceAnchor::default(),
        );
        exit = builder.create_block();
        exit_a = builder.append_block_parameter(
            exit,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        exit_b = builder.append_block_parameter(
            exit,
            callable_representation,
            Loom::lir::types::LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        for parameter in [header_a, header_b, body_a, body_b, exit_a, exit_b] {
            builder.set_value_ownership(
                parameter,
                Loom::lir::function::ValueOwnership::Owned {
                    origin: Loom::lir::function::OwnedOrigin::Retain,
                },
            );
        }
        builder
            .terminate(
                loop_entry,
                Loom::lir::inst::Terminator::Jump {
                    target: header,
                    args: smallvec::smallvec![retained_a, retained_b, initial_count],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        let done = builder.append_instruction(
            header,
            Instruction::ICmp {
                cond: IntCondition::Eq,
                lhs: header_count,
                rhs: zero,
            },
            &[bool_representation],
            &[Loom::lir::types::LirType::Bool],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                header,
                Loom::lir::inst::Terminator::Branch {
                    condition: done,
                    then_target: exit,
                    then_args: smallvec::smallvec![header_a, header_b],
                    else_target: body,
                    else_args: smallvec::smallvec![header_a, header_b, header_count],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        let one = builder.append_instruction(
            body,
            Instruction::IConst { value: 1 },
            &[i64_representation],
            &[Loom::lir::types::LirType::I64],
            SourceAnchor::default(),
        )[0];
        let next = builder.append_instruction(
            body,
            Instruction::ISubWrapping {
                lhs: body_count,
                rhs: one,
            },
            &[i64_representation],
            &[Loom::lir::types::LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                body,
                Loom::lir::inst::Terminator::Jump {
                    target: header,
                    args: smallvec::smallvec![body_a, body_b, next],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.append_instruction(
            exit,
            Instruction::Release { value: exit_a },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder.append_instruction(
            exit,
            Instruction::Release { value: exit_b },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder
            .terminate(
                exit,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![zero],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
    }
    let entry_atom_a = lir.functions[loop_owner]
        .ownership_provenance
        .create_owned_atom(
            callable_representation,
            Loom::lir::provenance::OwnershipAtomSource::Retain,
        );
    let entry_atom_b = lir.functions[loop_owner]
        .ownership_provenance
        .create_owned_atom(
            callable_representation,
            Loom::lir::provenance::OwnershipAtomSource::Retain,
        );
    lir.functions[loop_owner].values[retained_a].ownership_atom = Some(entry_atom_a).into();
    lir.functions[loop_owner].values[retained_b].ownership_atom = Some(entry_atom_b).into();
    lir.functions[loop_owner]
        .ownership_provenance
        .record_bundle(
            smallvec::smallvec![retained_a],
            callable_representation,
            Some(entry_atom_a),
        );
    lir.functions[loop_owner]
        .ownership_provenance
        .record_bundle(
            smallvec::smallvec![retained_b],
            callable_representation,
            Some(entry_atom_b),
        );
    let phi_atom_a = lir.functions[loop_owner]
        .ownership_provenance
        .create_owned_phi(
            callable_representation,
            smallvec::smallvec![Loom::lir::provenance::OwnershipPhiIncoming {
                edge: Loom::lir::provenance::CfgEdgeId {
                    source: loop_entry,
                    successor_ordinal: 0,
                },
                atom: entry_atom_a,
            }],
        );
    let phi_atom_b = lir.functions[loop_owner]
        .ownership_provenance
        .create_owned_phi(
            callable_representation,
            smallvec::smallvec![Loom::lir::provenance::OwnershipPhiIncoming {
                edge: Loom::lir::provenance::CfgEdgeId {
                    source: loop_entry,
                    successor_ordinal: 0,
                },
                atom: entry_atom_b,
            }],
        );
    let phi_a = match lir.functions[loop_owner].ownership_provenance.atoms[phi_atom_a].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Owned {
            source: Loom::lir::provenance::OwnershipAtomSource::OwnershipPhi(phi),
            ..
        } => phi,
        _ => unreachable!(),
    };
    let phi_b = match lir.functions[loop_owner].ownership_provenance.atoms[phi_atom_b].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Owned {
            source: Loom::lir::provenance::OwnershipAtomSource::OwnershipPhi(phi),
            ..
        } => phi,
        _ => unreachable!(),
    };
    lir.functions[loop_owner].ownership_provenance.phis[phi_a]
        .incoming
        .push(Loom::lir::provenance::OwnershipPhiIncoming {
            edge: Loom::lir::provenance::CfgEdgeId {
                source: body,
                successor_ordinal: 0,
            },
            atom: phi_atom_a,
        });
    lir.functions[loop_owner].ownership_provenance.phis[phi_b]
        .incoming
        .push(Loom::lir::provenance::OwnershipPhiIncoming {
            edge: Loom::lir::provenance::CfgEdgeId {
                source: body,
                successor_ordinal: 0,
            },
            atom: phi_atom_b,
        });
    for (value, atom) in [
        (header_a, phi_atom_a),
        (body_a, phi_atom_a),
        (exit_a, phi_atom_a),
        (header_b, phi_atom_b),
        (body_b, phi_atom_b),
        (exit_b, phi_atom_b),
    ] {
        lir.functions[loop_owner].values[value].ownership_atom = Some(atom).into();
        lir.functions[loop_owner]
            .ownership_provenance
            .record_bundle(
                smallvec::smallvec![value],
                callable_representation,
                Some(atom),
            );
    }
    lir.functions[loop_owner]
        .ownership_provenance
        .record_edge_action(
            Loom::lir::provenance::CfgEdgeId {
                source: loop_entry,
                successor_ordinal: 0,
            },
            header,
            Loom::lir::provenance::EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom: entry_atom_a,
                result_phi: phi_atom_a,
                destination_parameter: 0,
            },
        )
        .unwrap();
    lir.functions[loop_owner]
        .ownership_provenance
        .record_edge_action(
            Loom::lir::provenance::CfgEdgeId {
                source: loop_entry,
                successor_ordinal: 0,
            },
            header,
            Loom::lir::provenance::EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom: entry_atom_b,
                result_phi: phi_atom_b,
                destination_parameter: 1,
            },
        )
        .unwrap();
    (
        lir,
        factory,
        selector_factory,
        same_selector_factory,
        projector_factory,
        cleanup,
        loop_owner,
    )
}

fn lower_static_callable_capture() -> (
    Loom::lir::LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    let mut structures = StructureGraph::new();
    let unit_structure = structures.nodes.push(ConcreteStructure::Unit);
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, i64_structure],
    });

    let mut graph = MonoCatGraph::new();
    let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let one = graph.add_node(
        MonoCatNode::CatConstant("1".into()),
        SourceAnchor::default(),
    );
    let add_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: argument,
            right: one,
        },
        SourceAnchor::default(),
    );
    let add = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let increment_root = graph.add_node(
        MonoCatNode::CatCompose {
            outer: add,
            inner: add_arguments,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let increment_helper = module.definitions.push(MonoCatDefinition {
        name: "static_capture.increment".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: increment_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let unit_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let increment_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[increment_helper] = Some(increment_signature);
    module.callable_signatures.outputs_by_definition[increment_helper] = Some(i64_object);
    let increment_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(increment_signature));

    let increment_factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: increment_helper,
            captures: smallvec::smallvec![],
        },
        SourceAnchor::default(),
    );
    let increment_factory_definition = module.definitions.push(MonoCatDefinition {
        name: "static_capture.make_increment".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 0,
        root: increment_factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: unit_structure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let increment_factory_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: unit_object,
        codomain: increment_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[increment_factory_definition] =
        Some(increment_factory_signature);
    module.callable_signatures.outputs_by_definition[increment_factory_definition] =
        Some(increment_object);

    let wrapper_environment = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let first_capture = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let captured_increment = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: first_capture,
            inner: wrapper_environment,
        },
        SourceAnchor::default(),
    );
    let wrapper_argument = module
        .graph
        .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let wrapper_root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: captured_increment,
            arguments: smallvec::smallvec![wrapper_argument],
        },
        SourceAnchor::default(),
    );
    let wrapper_helper = module.definitions.push(MonoCatDefinition {
        name: "static_capture.wrapper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: wrapper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    module.callable_signatures.by_definition[wrapper_helper] = Some(increment_signature);
    module.callable_signatures.outputs_by_definition[wrapper_helper] = Some(i64_object);
    let wrapper_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(increment_signature));

    let wrapper_factory_root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: wrapper_helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let wrapper_factory_definition = module.definitions.push(MonoCatDefinition {
        name: "static_capture.generic_wrap".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: wrapper_factory_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_structure,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let wrapper_factory_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: increment_object,
        codomain: wrapper_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[wrapper_factory_definition] =
        Some(wrapper_factory_signature);
    module.callable_signatures.outputs_by_definition[wrapper_factory_definition] =
        Some(wrapper_object);

    let lir = lower_fixture(module, structures);
    let find = |definition| {
        lir.functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(definition))
            .map(|(function, _)| function)
            .unwrap()
    };
    let increment_factory = find(increment_factory_definition);
    let wrapper_factory = find(wrapper_factory_definition);
    (lir, increment_factory, wrapper_factory)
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
            primitive: PrimitiveId::I64AddWrapping,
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
    let lir = lower_fixture(module, structures);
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

fn lower_catfix_factorial() -> (
    Loom::lir::LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    let mut structures = StructureGraph::new();
    let unit = structures.nodes.push(ConcreteStructure::Unit);
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let closure_structure = structures.nodes.push(ConcreteStructure::Closure);
    let closure_and_i64 = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_structure, i64_structure],
    });

    let mut graph = MonoCatGraph::new();
    let environment = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::default());
    let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let zero = graph.add_node(
        MonoCatNode::CatConstant("0".into()),
        SourceAnchor::default(),
    );
    let condition_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: argument,
            right: zero,
        },
        SourceAnchor::default(),
    );
    let equals = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64Eq,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let condition = graph.add_node(
        MonoCatNode::CatCompose {
            outer: equals,
            inner: condition_arguments,
        },
        SourceAnchor::default(),
    );
    let one = graph.add_node(
        MonoCatNode::CatConstant("1".into()),
        SourceAnchor::default(),
    );
    let decrement_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: argument,
            right: one,
        },
        SourceAnchor::default(),
    );
    let subtract = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64SubWrapping,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let decremented = graph.add_node(
        MonoCatNode::CatCompose {
            outer: subtract,
            inner: decrement_arguments,
        },
        SourceAnchor::default(),
    );
    let recursive_call = graph.add_node(
        MonoCatNode::CatEval {
            closure: environment,
            arguments: smallvec::smallvec![decremented],
        },
        SourceAnchor::default(),
    );
    let multiply_arguments = graph.add_node(
        MonoCatNode::CatFanout {
            left: argument,
            right: recursive_call,
        },
        SourceAnchor::default(),
    );
    let multiply = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64MulWrapping,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let recursive_product = graph.add_node(
        MonoCatNode::CatCompose {
            outer: multiply,
            inner: multiply_arguments,
        },
        SourceAnchor::default(),
    );
    let helper_root = graph.add_node(
        MonoCatNode::CatIf {
            cond: condition,
            then_branch: one,
            else_branch: recursive_product,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "catfix.factorial.helper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_and_i64,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    declare_i64_callable_protocol(&mut module, helper);
    let fix = module.graph.add_node(
        MonoCatNode::CatFix { func: helper },
        SourceAnchor::default(),
    );
    let initializer = module.definitions.push(MonoCatDefinition {
        name: "catfix.factorial".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 0,
        root: fix,
        signature: Some(ConcreteMorphismSignature {
            source: unit,
            target: closure_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let helper_signature = module.callable_signatures.by_definition[helper].unwrap();
    let callable_output = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(helper_signature));
    module.callable_signatures.outputs_by_definition[initializer] = Some(callable_output);

    // The initializer executes Unit -> Callable; the helper's i64 -> i64
    // protocol describes invoking the result, not entering this CatFix root.
    let unit_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    module.node_semantic_signatures[fix] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: unit_object,
            target: callable_output,
        });

    let lir = lower_fixture(module, structures);
    let find = |definition| {
        lir.functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(definition))
            .map(|(function, _)| function)
            .unwrap()
    };
    let initializer = find(initializer);
    let helper = find(helper);
    (lir, initializer, helper)
}

fn lower_mutual_parity() -> (
    Loom::lir::LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    let mut structures = StructureGraph::new();
    let i64_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
    let mut graph = MonoCatGraph::new();
    let even_placeholder = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let odd_placeholder = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let mut module = MonoCatModule::new(graph);
    let even = module.definitions.push(MonoCatDefinition {
        name: "mutual.even".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: even_placeholder,
        signature: Some(ConcreteMorphismSignature {
            source: i64_structure,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let odd = module.definitions.push(MonoCatDefinition {
        name: "mutual.odd".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: odd_placeholder,
        signature: Some(ConcreteMorphismSignature {
            source: i64_structure,
            target: i64_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let build = |module: &mut MonoCatModule, callee: DefId, base: i64| {
        let argument = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let zero = module.graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        );
        let condition_arguments = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: argument,
                right: zero,
            },
            SourceAnchor::default(),
        );
        let equals = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64Eq,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let condition = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: equals,
                inner: condition_arguments,
            },
            SourceAnchor::default(),
        );
        let one = module.graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::default(),
        );
        let decrement_arguments = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: argument,
                right: one,
            },
            SourceAnchor::default(),
        );
        let subtract = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64SubWrapping,
                arity: 2,
            },
            SourceAnchor::default(),
        );
        let decremented = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: subtract,
                inner: decrement_arguments,
            },
            SourceAnchor::default(),
        );
        let recursive = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee,
                args: decremented,
            },
            SourceAnchor::default(),
        );
        let base = module.graph.add_node(
            MonoCatNode::CatConstant(base.to_string()),
            SourceAnchor::default(),
        );
        module.graph.add_node(
            MonoCatNode::CatIf {
                cond: condition,
                then_branch: base,
                else_branch: recursive,
            },
            SourceAnchor::default(),
        )
    };
    module.definitions[even].root = build(&mut module, odd, 1);
    module.definitions[odd].root = build(&mut module, even, 0);

    let lir = lower_fixture(module, structures);
    let find = |definition| {
        lir.functions
            .iter()
            .find(|(_, function)| function.source_def_id() == Some(definition))
            .map(|(function, _)| function)
            .unwrap()
    };
    let even = find(even);
    let odd = find(odd);
    (lir, even, odd)
}

#[test]
fn jit_double_plus_one_matches_interpreter() {
    let (artifact, entry) = differential("double_plus_one", &[vec![4]], &[9]);
    let clif = artifact.clif(entry).unwrap();
    let multiply = clif.find("smul_overflow").unwrap();
    assert!(clif[multiply..].contains("sadd_overflow"));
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
    assert!(audit.block_count >= 5);
    assert!(audit.jump_edges >= 3);
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.max_block_parameter_components, 2);
    assert_eq!(audit.max_edge_argument_components, 2);
}

#[test]
#[ignore = "F-1: fixture uses the pre-EI80 single-pair self-call; two-parameter tail loops are not built yet; revisit at the Foundation syntax pin (owner decision 2026-10-05)"]
fn jit_factorial_matches_interpreter_loop() {
    let (artifact, entry) = differential("iterate_factorial", &[vec![5, 1]], &[120]);
    let audit = artifact.audit(entry).unwrap();
    assert!(audit.block_count >= 5);
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.max_block_parameter_components, 3);
    assert_eq!(audit.max_edge_argument_components, 3);
    assert!(artifact.clif(entry).unwrap().contains("smul_overflow"));
}

#[test]
#[ignore = "F-1: fixture uses the pre-EI80 single-pair self-call; two-parameter tail loops are not built yet; revisit at the Foundation syntax pin (owner decision 2026-10-05)"]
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
fn jit_non_tail_recursive_factorial_matches_interpreter() {
    let (artifact, entry) = differential(
        "recursive_factorial",
        &[vec![0], vec![5], vec![10]],
        &[1, 120, 3_628_800],
    );
    let audit = artifact.audit(entry).unwrap();
    assert!(audit.verified);
    let clif = artifact.clif(entry).unwrap();
    assert!(clif.contains("call fn"));
    assert!(!clif.contains("call_indirect"));
}

#[test]
fn jit_catfix_recurses_through_the_borrowed_current_environment_without_a_self_cycle() {
    let (module, initializer, helper) = lower_catfix_factorial();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let factorial = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("CatFix initialization trapped: {trap:?}"),
    };
    assert_eq!(factorial.disposition(), NativeRootDisposition::OwnedRcHeap);
    assert_eq!(
        factorial.invoke(&[NativeScalar::I64(10)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(3_628_800)])
    );
    let trace_before_drop = artifact.runtime_state().events;
    assert_eq!(
        trace_before_drop
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Retain { .. }))
            .count(),
        0,
        "recursive invocation must borrow the current environment"
    );
    let helper_clif = artifact.clif(helper).unwrap();
    assert!(helper_clif.contains("call fn"));
    assert!(!helper_clif.contains("call_indirect"));
    drop(factorial);
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Free { .. }))
            .count(),
        1
    );
}

#[test]
fn jit_captured_tail_recursion_borrows_one_environment_across_the_loop() {
    let module = lower("captured_tail_recursion");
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
    let factory = match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory initialization trapped: {trap:?}"),
    };
    let countdown = match factory.invoke_closure(&[NativeScalar::I64(3)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => {
            panic!("captured recursion creation trapped: {trap:?}")
        }
    };
    assert_eq!(
        countdown.invoke(&[NativeScalar::I64(250)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(3)])
    );
    assert_eq!(
        artifact
            .runtime_state()
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Retain { .. }))
            .count(),
        0,
        "tail recurrence must not retain the captured current environment"
    );
    drop(countdown);
    drop(factory);
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
}

#[test]
fn jit_mutual_recursion_reuses_declaration_first_function_ids() {
    let (module, even, odd) = lower_mutual_parity();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(even, &[NativeScalar::I64(100)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(1)])
    );
    assert_eq!(
        artifact.invoke(odd, &[NativeScalar::I64(101)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(1)])
    );
    assert!(artifact.clif(even).unwrap().contains("call fn"));
    assert!(artifact.clif(odd).unwrap().contains("call fn"));
}

#[test]
fn jit_recursion_limit_returns_status_without_touching_the_host_result() {
    let (module, even, _) = lower_mutual_parity();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    artifact.set_debug_recursion_limit(Some(16));
    let sentinel = NativeScalar::I64(0x5a5a_1234_4321_5a5a);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(even, &[NativeScalar::I64(100)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::RecursionLimit)
    );
    assert_eq!(output, [sentinel]);
    assert_eq!(
        artifact.runtime_state().maximum_observed_recursion_depth,
        16
    );

    artifact.set_debug_recursion_limit(None);
    assert_eq!(
        artifact.invoke(even, &[NativeScalar::I64(10)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(1)])
    );
}

#[test]
fn jit_entry_guard_cleans_an_explicitly_consumed_callable_parameter() {
    let module = lower("wrap_consume");
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let factory = legal
        .functions
        .iter()
        .find(|(_, function)| function.name == "make_adder")
        .map(|(function, _)| function)
        .unwrap();
    let consumer_initializer = legal
        .functions
        .iter()
        .find(|(_, function)| function.name == "wrap_consume")
        .map(|(function, _)| function)
        .unwrap();
    let plan = legal
        .functions
        .values()
        .map(|function| &function.entry_ownership)
        .find(|plan| !plan.parameters.is_empty())
        .expect("wrap_consume lowering has no consumed callable entry plan");
    assert_eq!(plan.parameters.len(), 1);
    assert_eq!(plan.parameters[0].component, 1);
    assert_eq!(
        plan.parameters[0].convention,
        Loom::lir::types::ParameterOwnership::Consumed
    );
    assert_eq!(plan.initial_cleanup.as_ref().unwrap().operands.len(), 1);

    let artifact = native_jit::compile(legal).unwrap();
    let factory = match artifact.create_closure(factory, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory initializer trapped: {trap:?}"),
    };
    let inner = match factory.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("inner factory trapped: {trap:?}"),
    };
    let consumer = match artifact.create_closure(consumer_initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("consumer initializer trapped: {trap:?}"),
    };
    let before_alias_rejection = artifact.runtime_state();
    assert!(matches!(
        consumer.invoke_closure_with_arguments(&[NativeArgument::ConsumedClosure(&consumer)]),
        Err(native_jit::NativeJitError::ConsumedBorrowedClosureAlias {
            consumed_argument: 0,
            borrowed_position: native_jit::NativeClosureBorrowPosition::CallablePrefix,
        })
    ));
    assert_eq!(artifact.runtime_state(), before_alias_rejection);
    assert!(
        consumer
            .invoke_closure_with_arguments(&[NativeArgument::Closure(&inner)])
            .is_err(),
        "a borrowed host handle must not silently satisfy a consumed parameter"
    );
    artifact.set_debug_recursion_limit(Some(0));
    assert!(matches!(
        consumer
            .invoke_closure_with_arguments(&[NativeArgument::ConsumedClosure(&inner)])
            .unwrap(),
        NativeClosureOutcome::Trapped(NativeTrapCode::RecursionLimit)
    ));
    artifact.set_debug_recursion_limit(None);

    let state = artifact.runtime_state();
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Release { .. }))
            .count(),
        1
    );
    assert_eq!(state.maximum_observed_recursion_depth, 1);
    assert_eq!(state.current_recursion_depth, 0);
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert!(inner.invoke(&[NativeScalar::I64(3)]).is_err());
    drop(inner);
    drop(consumer);
    drop(factory);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_recursive_failure_preserves_status_and_host_result() {
    let module = lower("recursive_failure");
    let (entry, _) = scalar_entry(&module, &[]);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let sentinel = NativeScalar::I64(0x3c3c_1234_4321_3c3c);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(12)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
    assert_eq!(output, [sentinel]);
    assert_eq!(
        artifact.runtime_state().maximum_observed_recursion_depth,
        13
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
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
    );
}

#[test]
fn native_integer_families_preserve_exact_overflow_semantics() {
    let (checked, checked_entry) =
        compile_exact_integer_instruction(|lhs, rhs| Instruction::IAddChecked { lhs, rhs }, 1);
    assert_eq!(
        checked
            .invoke(checked_entry, &[NativeScalar::I64(i64::MAX)])
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
    );

    let (wrapping, wrapping_entry) =
        compile_exact_integer_instruction(|lhs, rhs| Instruction::IAddWrapping { lhs, rhs }, 1);
    assert_eq!(
        wrapping
            .invoke(wrapping_entry, &[NativeScalar::I64(i64::MAX)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MIN)])
    );

    let (saturating, saturating_entry) =
        compile_exact_integer_instruction(|lhs, rhs| Instruction::IAddSaturating { lhs, rhs }, 1);
    assert_eq!(
        saturating
            .invoke(saturating_entry, &[NativeScalar::I64(i64::MAX)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MAX)])
    );

    let (multiply, multiply_entry) =
        compile_exact_integer_instruction(|lhs, rhs| Instruction::IMulSaturating { lhs, rhs }, 2);
    assert_eq!(
        multiply
            .invoke(multiply_entry, &[NativeScalar::I64(i64::MAX)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MAX)])
    );
    assert_eq!(
        multiply
            .invoke(multiply_entry, &[NativeScalar::I64(i64::MIN)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MIN)])
    );

    for (operation, constant) in [
        (
            (|lhs, rhs| Instruction::ISubChecked { lhs, rhs }) as fn(_, _) -> Instruction,
            1,
        ),
        (
            (|lhs, rhs| Instruction::IMulChecked { lhs, rhs }) as fn(_, _) -> Instruction,
            -1,
        ),
        (
            (|value, _| Instruction::INegChecked { value }) as fn(_, _) -> Instruction,
            0,
        ),
    ] {
        let (artifact, entry) = compile_exact_integer_instruction(operation, constant);
        assert_eq!(
            artifact
                .invoke(entry, &[NativeScalar::I64(i64::MIN)])
                .unwrap(),
            ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
        );
    }

    let (subtract, subtract_entry) =
        compile_exact_integer_instruction(|lhs, rhs| Instruction::ISubSaturating { lhs, rhs }, 1);
    assert_eq!(
        subtract
            .invoke(subtract_entry, &[NativeScalar::I64(i64::MIN)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MIN)])
    );
    let (negate, negate_entry) =
        compile_exact_integer_instruction(|value, _| Instruction::INegSaturating { value }, 0);
    assert_eq!(
        negate
            .invoke(negate_entry, &[NativeScalar::I64(i64::MIN)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MAX)])
    );
}

fn w0d_instruction(primitive: PrimitiveId, values: &[Loom::lir::ids::ValueId]) -> Instruction {
    use PrimitiveId::*;
    let lhs = values[0];
    let rhs = values.get(1).copied().unwrap_or(lhs);
    match primitive {
        I64AddChecked => Instruction::IAddChecked { lhs, rhs },
        I64AddWrapping => Instruction::IAddWrapping { lhs, rhs },
        I64AddSaturating => Instruction::IAddSaturating { lhs, rhs },
        I64SubChecked => Instruction::ISubChecked { lhs, rhs },
        I64SubWrapping => Instruction::ISubWrapping { lhs, rhs },
        I64SubSaturating => Instruction::ISubSaturating { lhs, rhs },
        I64MulChecked => Instruction::IMulChecked { lhs, rhs },
        I64MulWrapping => Instruction::IMulWrapping { lhs, rhs },
        I64MulSaturating => Instruction::IMulSaturating { lhs, rhs },
        I64NegChecked => Instruction::INegChecked { value: lhs },
        I64NegWrapping => Instruction::INegWrapping { value: lhs },
        I64NegSaturating => Instruction::INegSaturating { value: lhs },
        I64DivChecked => Instruction::IDivChecked { lhs, rhs },
        I64ModChecked => Instruction::IModChecked { lhs, rhs },
        I64ShiftLeftChecked => Instruction::IShiftLeftChecked {
            value: lhs,
            count: rhs,
        },
        I64ShiftRightChecked => Instruction::IShiftRightChecked {
            value: lhs,
            count: rhs,
        },
        _ => panic!("not a W0-D integer primitive"),
    }
}

fn w0d_integer_module(
    primitive: PrimitiveId,
    left_associated: Option<bool>,
) -> (LirModule, Loom::lir::ids::LirFunctionId) {
    let mut module = LirModule::new();
    let representation = module.representations.builtins.machine_i64;
    let provenance = SourceAnchor::default();
    let parameter = AbiParameter {
        ty: LirType::I64,
        representation,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Trivial,
    };
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "w0d_matrix".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: std::iter::repeat_n(parameter, primitive.semantic_arity()).collect(),
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation,
                ownership: ResultOwnership::Trivial
            }],
        },
        provenance.clone(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let block = builder.create_block();
    builder.set_entry_block(block).unwrap();
    let parameters = (0..primitive.semantic_arity())
        .map(|_| {
            builder.append_block_parameter(block, representation, LirType::I64, provenance.clone())
        })
        .collect::<Vec<_>>();
    let mut emit = |operation| {
        builder.append_instruction(
            block,
            operation,
            &[representation],
            &[LirType::I64],
            provenance.clone(),
        )[0]
    };
    let result = if let Some(left) = left_associated {
        assert_eq!(primitive, PrimitiveId::I64AddChecked);
        let minus_one = emit(Instruction::IConst { value: -1 });
        if left {
            let inner = emit(Instruction::IAddChecked {
                lhs: parameters[0],
                rhs: parameters[1],
            });
            emit(Instruction::IAddChecked {
                lhs: inner,
                rhs: minus_one,
            })
        } else {
            let inner = emit(Instruction::IAddChecked {
                lhs: parameters[1],
                rhs: minus_one,
            });
            emit(Instruction::IAddChecked {
                lhs: parameters[0],
                rhs: inner,
            })
        }
    } else {
        emit(w0d_instruction(primitive, &parameters))
    };
    builder
        .terminate(
            block,
            Loom::lir::inst::Terminator::Return {
                values: smallvec::smallvec![result],
            },
            provenance,
        )
        .unwrap();
    builder.finish().unwrap();
    let entry = module.functions.push(function);
    (module, entry)
}

fn w0d_failure(
    failure: Loom::compiler::primitive_semantics::PrimitiveFailure,
    primitive: PrimitiveId,
) -> (&'static str, NativeTrapCode) {
    use Loom::compiler::primitive_semantics::PrimitiveFailure::*;
    match failure {
        IntegerOverflow => ("Integer overflow", NativeTrapCode::IntegerOverflow),
        SignedDivisionOverflow => ("Signed division overflow", NativeTrapCode::IntegerOverflow),
        IntegerDivisionByZero => (
            if primitive == PrimitiveId::I64DivChecked {
                "Division by zero"
            } else {
                "Modulo by zero"
            },
            NativeTrapCode::IntegerDivisionByZero,
        ),
        InvalidShiftCount => ("Invalid shift count", NativeTrapCode::InvalidBounds),
    }
}

#[test]
fn w0d_sixteen_identity_boundary_matrix_agrees_across_available_execution_tiers() {
    use Loom::compiler::primitive_semantics::{
        self as semantics, ConstantEvaluation, PrimitiveConstant, w0d_cases,
    };
    let mut visited = 0;
    for primitive in w0d_cases::IDENTITIES {
        let (module, entry) = w0d_integer_module(primitive, None);
        let mut interpreter = Interpreter::validate(&module).unwrap();
        let rows = w0d_cases::cases(primitive);
        let interpreted_rows = rows
            .iter()
            .map(|row| {
                interpreter.call(
                    entry,
                    &row.inputs
                        .iter()
                        .copied()
                        .map(RuntimeValue::I64)
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
        let target = module.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = native_jit::compile(legal).unwrap();
        let context = semantics::PrimitiveEvaluationContext {
            target: target.compact_fingerprint(),
            integer_semantics: semantics::IntegerSemantics::ExactI64,
            float_semantics: semantics::FloatSemantics::Unsupported,
        };
        for (row, interpreted) in rows.into_iter().zip(interpreted_rows) {
            visited += 1;
            let operands = row
                .inputs
                .iter()
                .map(|v| Some(PrimitiveConstant::I64(*v)))
                .collect::<Vec<_>>();
            let expected = match row.expected {
                Ok(v) => ConstantEvaluation::Value(PrimitiveConstant::I64(v)),
                Err(e) => ConstantEvaluation::KnownFailure(e),
            };
            assert_eq!(
                semantics::evaluate_primitive_constant(primitive, &operands, &context),
                expected,
                "{primitive:?}: {row:?}"
            );
            let args = row
                .inputs
                .iter()
                .copied()
                .map(NativeScalar::I64)
                .collect::<Vec<_>>();
            let sentinel = NativeScalar::I64(0x5a5a_1234_4321_5a5a);
            let mut output = [sentinel];
            let native = artifact.invoke_into(entry, &args, &mut output).unwrap();
            match row.expected {
                Ok(value) => {
                    assert_eq!(
                        interpreted,
                        Ok(smallvec::smallvec![RuntimeValue::I64(value)]),
                        "{primitive:?}: {row:?}"
                    );
                    assert_eq!(
                        native,
                        ExecutionOutcome::Returned(vec![NativeScalar::I64(value)]),
                        "{primitive:?}: {row:?}"
                    );
                    assert_eq!(output, [NativeScalar::I64(value)]);
                }
                Err(failure) => {
                    let (message, trap) = w0d_failure(failure, primitive);
                    assert_eq!(interpreted, Err(message.into()), "{primitive:?}: {row:?}");
                    assert_eq!(
                        native,
                        ExecutionOutcome::Trapped(trap),
                        "{primitive:?}: {row:?}"
                    );
                    assert_eq!(output, [sentinel], "failed primitive published output");
                }
            }
        }
    }
    assert_eq!(visited, 340);
}

#[test]
fn w0d_checked_add_ordered_failure_is_not_associative() {
    use Loom::compiler::primitive_semantics::*;
    let context = PrimitiveEvaluationContext {
        target: Loom::compiler::target_layout::TargetLayoutFingerprint(0),
        integer_semantics: IntegerSemantics::ExactI64,
        float_semantics: FloatSemantics::Unsupported,
    };
    let add = |a, b| {
        evaluate_primitive_constant(
            PrimitiveId::I64AddChecked,
            &[
                Some(PrimitiveConstant::I64(a)),
                Some(PrimitiveConstant::I64(b)),
            ],
            &context,
        )
    };
    assert_eq!(
        add(i64::MAX, 1),
        ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)
    );
    let ConstantEvaluation::Value(PrimitiveConstant::I64(inner)) = add(1, -1) else {
        panic!("inner sum must be zero")
    };
    assert_eq!(
        add(i64::MAX, inner),
        ConstantEvaluation::Value(PrimitiveConstant::I64(i64::MAX))
    );
    for left in [true, false] {
        let (module, entry) = w0d_integer_module(PrimitiveId::I64AddChecked, Some(left));
        let result = Interpreter::validate(&module)
            .unwrap()
            .call(entry, &[RuntimeValue::I64(i64::MAX), RuntimeValue::I64(1)]);
        assert_eq!(
            result,
            if left {
                Err("Integer overflow".into())
            } else {
                Ok(smallvec::smallvec![RuntimeValue::I64(i64::MAX)])
            }
        );
        let target = module.selected_target.clone();
        let artifact = native_jit::compile(
            legalize_storage(
                OwnershipValidatedLirModule::validate(module).unwrap(),
                &target,
            )
            .unwrap(),
        )
        .unwrap();
        let sentinel = NativeScalar::I64(123);
        let mut output = [sentinel];
        let outcome = artifact
            .invoke_into(
                entry,
                &[NativeScalar::I64(i64::MAX), NativeScalar::I64(1)],
                &mut output,
            )
            .unwrap();
        assert_eq!(
            outcome,
            if left {
                ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
            } else {
                ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MAX)])
            }
        );
        assert_eq!(
            output,
            [if left {
                sentinel
            } else {
                NativeScalar::I64(i64::MAX)
            }]
        );
    }
}

#[test]
fn w0d_shift_failure_identity_crosses_all_boundaries() {
    use Loom::compiler::effect_audit::{
        EffectAudit, OrderedFailureExpr, RecoverableFailureIdentity,
    };
    use Loom::lir::status::BackendStatusIdentity;
    for primitive in [
        PrimitiveId::I64ShiftLeftChecked,
        PrimitiveId::I64ShiftRightChecked,
    ] {
        let facts = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive,
            arity: 2,
        })
        .unwrap();
        assert_eq!(
            facts.intrinsic.failure.ordered_failures,
            OrderedFailureExpr::PrioritizedCases(Box::new([
                RecoverableFailureIdentity::InvalidBounds
            ]))
        );
        let (module, entry) = w0d_integer_module(primitive, None);
        let target = module.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        let report = legal.cleanup_validation_report().functions[entry]
            .as_ref()
            .unwrap();
        assert_eq!(report.recoverable_instructions.len(), 1);
        let binding = &report.recoverable_instructions[0];
        assert_eq!(
            binding.statuses.as_ref(),
            [BackendStatusIdentity::InvalidBounds]
        );
        assert_eq!(binding.statuses[0].encode().unwrap(), 6);
        assert!(binding.cleanup.is_none());
        let site = binding.backend_site;
        let artifact = native_jit::compile(legal).unwrap();
        let emitted = artifact.cleanup_emission_report().functions[entry]
            .as_ref()
            .unwrap();
        assert_eq!(emitted.failure_exits.len(), 1);
        assert_eq!(emitted.failure_exits[0].backend_site, site);
        assert_eq!(
            emitted.failure_exits[0].status,
            BackendStatusIdentity::InvalidBounds
        );
        assert_eq!(emitted.failure_exits[0].status.encode().unwrap(), 6);
        assert_eq!(emitted.failure_exits[0].cleanup_actions, 0);
        assert!(emitted.cleanup_pads.is_empty());
        // The function's entry recursion guard has a separate failure status;
        // failure_exits above is the exact instruction-origin shift binding.
        assert_eq!(
            emitted.failure_status_writes,
            1 + u16::from(emitted.recursion_guarded)
        );
        for count in [-1, 64] {
            let mut output = [NativeScalar::I64(99)];
            assert_eq!(
                artifact
                    .invoke_into(
                        entry,
                        &[NativeScalar::I64(1), NativeScalar::I64(count)],
                        &mut output
                    )
                    .unwrap(),
                ExecutionOutcome::Trapped(NativeTrapCode::InvalidBounds)
            );
            assert_eq!(output, [NativeScalar::I64(99)]);
        }
    }
}

#[test]
fn native_checked_shift_rejects_hardware_masking_counts() {
    let (artifact, entry) = compile_exact_integer_instruction(
        |count, value| Instruction::IShiftLeftChecked { value, count },
        1,
    );
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(63)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(i64::MIN)])
    );
    for count in [-1, 64] {
        assert_eq!(
            artifact.invoke(entry, &[NativeScalar::I64(count)]).unwrap(),
            ExecutionOutcome::Trapped(NativeTrapCode::InvalidBounds)
        );
    }

    let (right, right_entry) = compile_exact_integer_instruction(
        |value, count| Instruction::IShiftRightChecked { value, count },
        1,
    );
    assert_eq!(
        right.invoke(right_entry, &[NativeScalar::I64(-8)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(-4)])
    );
}

#[test]
fn foundation_host_result_pair_publishes_only_after_complete_success() {
    // This source fixture uses the existing private backend-regression linker.
    // Ordinary production compilation still stops at UsageLinearity.
    let module = lower("foundation_host_result_pair");
    let (entry, environment) = callable_entry(&module);
    let function = &module.functions[entry];
    let block = function.entry_block.unwrap();
    let computations = function.blocks[block]
        .instructions
        .iter()
        .filter_map(
            |instruction| match function.instructions[*instruction].operation {
                Instruction::IAddChecked { .. } => Some("add"),
                Instruction::IModChecked { .. } => Some("remainder"),
                Instruction::IDivChecked { .. } => Some("divide"),
                _ => None,
            },
        )
        .collect::<Vec<_>>();
    assert_eq!(computations, ["add", "remainder", "divide"]);

    // Independent source oracles: 14 + 1 finishes before 84 / (14 % 7)
    // fails; 11 gives (12, 21), and -11 gives (-10, -21). MAX % 7 is zero,
    // so MAX distinguishes the earlier add overflow from the later divide.
    let cases = [
        (
            14,
            Err(("Division by zero", NativeTrapCode::IntegerDivisionByZero)),
        ),
        (11, Ok([12, 21])),
        (
            i64::MAX,
            Err(("Integer overflow", NativeTrapCode::IntegerOverflow)),
        ),
        (-11, Ok([-10, -21])),
        (
            14,
            Err(("Division by zero", NativeTrapCode::IntegerDivisionByZero)),
        ),
    ];
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let interpreted_rows = cases
        .iter()
        .map(|(input, _)| {
            interpreter.call(
                entry,
                &[
                    RuntimeValue::Environment(environment),
                    RuntimeValue::I64(*input),
                ],
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
    drop(interpreter);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_eq!(
        legal.functions[entry]
            .physical_abi
            .host_results
            .components
            .iter()
            .map(|component| component.ty)
            .collect::<Vec<_>>(),
        [LirType::I64, LirType::I64]
    );
    let artifact = native_jit::compile(legal).unwrap();
    let mut output = [
        NativeScalar::I64(0x5a5a_1234_4321_5a5a),
        NativeScalar::I64(-0x1234_5678_7654_3210),
    ];
    // Reuse the output slice to check failure both before and after publication.
    for ((input, expected), interpreted) in cases.into_iter().zip(interpreted_rows) {
        let before = output;
        let native = artifact
            .invoke_into(entry, &[NativeScalar::I64(input)], &mut output)
            .unwrap();
        match expected {
            Ok(values) => {
                assert_eq!(
                    interpreted.unwrap().as_slice(),
                    &values.map(RuntimeValue::I64),
                    "source result for {input}"
                );
                let expected = values.map(NativeScalar::I64);
                assert_eq!(native, ExecutionOutcome::Returned(expected.to_vec()));
                assert_eq!(output, expected, "both result components for {input}");
            }
            Err((message, trap)) => {
                assert_eq!(
                    interpreted,
                    Err(message.into()),
                    "source failure for {input}"
                );
                assert_eq!(native, ExecutionOutcome::Trapped(trap));
                // This observes the public NativeScalar slice. Internal sret
                // scratch and the wrapper's raw output buffer are separate.
                assert_eq!(output, before, "failure published a component for {input}");
            }
        }
    }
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

    assert_stale_native_cleanup_authority_rejected(legal);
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
    let after_adoption = artifact.runtime_state();
    assert_eq!(after_adoption.live_objects, 1);
    assert_eq!(after_adoption.live_roots, 1);
    assert_eq!(
        after_adoption
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Retain { .. }))
            .count(),
        0,
        "produced callable adoption must not add a retain"
    );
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
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Release { .. }))
            .count(),
        1,
        "the adopted host root must release exactly once"
    );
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
fn jit_borrowed_callable_join_retains_only_the_selected_edge() {
    let (module, factory, selector_factory, _, _, _, _) = lower_borrowed_callable_joins();
    let selector = module
        .functions
        .iter()
        .find(|(_, function)| function.name == "borrowed_join.selector")
        .map(|(function, _)| function)
        .unwrap();
    let selector_function = &module.functions[selector];
    assert_eq!(selector_function.ownership_provenance.edge_plans.len(), 2);
    for plan in &selector_function.ownership_provenance.edge_plans {
        assert!(matches!(
            plan.actions.as_slice(),
            [
                Loom::lir::provenance::EdgeOwnershipAction::PromoteBorrowToOwned { .. },
                Loom::lir::provenance::EdgeOwnershipAction::MoveOwnedIntoPhi { .. },
            ]
        ));
    }

    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let selector_data = &legal.functions[selector];
    for plan in &selector_data.declared_edge_plans {
        let temporary = plan.actions.iter().find_map(|action| match action {
            Loom::lir::backend_legal::BackendDeclaredEdgeAction::PromoteBorrowToOwned {
                result_atom,
                ..
            } => Some(*result_atom),
            _ => None,
        });
        let phi = plan.actions.iter().find_map(|action| match action {
            Loom::lir::backend_legal::BackendDeclaredEdgeAction::MoveOwnedIntoPhi {
                result_phi,
                ..
            } => Some(*result_phi),
            _ => None,
        });
        let entry = selector_data.provenance_dataflow.block_entries[plan.destination].unwrap();
        let active = &selector_data.provenance_dataflow.frames[entry].active;
        assert!(active.iter().any(|binding| Some(binding.atom) == phi));
        assert!(!active.iter().any(|binding| Some(binding.atom) == temporary));
    }
    let artifact = native_jit::compile(legal).unwrap();
    let before_left = artifact.runtime_state();
    let left = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("left factory trapped: {trap:?}"),
    };
    let after_left = artifact.runtime_state();
    let left_object = after_left.events[before_left.events.len()..]
        .iter()
        .find_map(|event| match event {
            NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
            _ => None,
        })
        .unwrap();
    let right = match artifact
        .create_closure(factory, &[NativeScalar::I64(10)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("right factory trapped: {trap:?}"),
    };
    let after_right = artifact.runtime_state();
    let right_object = after_right.events[after_left.events.len()..]
        .iter()
        .find_map(|event| match event {
            NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
            _ => None,
        })
        .unwrap();
    assert_ne!(left_object, right_object);
    let selector_closure = match artifact
        .create_closure_with_arguments(
            selector_factory,
            &[
                NativeArgument::Closure(&left),
                NativeArgument::Closure(&right),
            ],
        )
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("selector factory trapped: {trap:?}"),
    };

    for (condition, expected, selected, inactive) in [
        (0_i64, 8_i64, left_object, right_object),
        (1_i64, 13_i64, right_object, left_object),
    ] {
        let before = artifact.runtime_state();
        assert_eq!(
            selector_closure
                .invoke(&[NativeScalar::I64(condition), NativeScalar::I64(3)])
                .unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)])
        );
        let after = artifact.runtime_state();
        let events = &after.events[before.events.len()..];
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    NormalizedOwnershipEvent::Retain { object } if *object == selected
                ))
                .count(),
            1
        );
        assert!(!events.iter().any(|event| matches!(
            event,
            NormalizedOwnershipEvent::Retain { object } if *object == inactive
        )));
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(
                    event,
                    NormalizedOwnershipEvent::Release { object } if *object == selected
                ))
                .count(),
            1,
            "the join-owned alias must be released exactly once"
        );
        assert_eq!(after.live_objects, 3);
        assert_eq!(after.live_roots, 3);
    }

    drop(selector_closure);
    assert_eq!(artifact.runtime_state().live_objects, 2);
    drop(left);
    assert_eq!(artifact.runtime_state().live_objects, 1);
    drop(right);
    let final_state = artifact.runtime_state();
    assert_eq!(final_state.live_objects, 0);
    assert_eq!(final_state.live_roots, 0);
}

#[test]
fn managed_callable_product_projection_borrows_from_the_complete_parent() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let mut found = false;
    for function in module.functions.values() {
        for (region, data) in function.ownership_provenance.regions.iter() {
            let Loom::lir::provenance::BorrowOrigin::Projection { source, .. } = data.origin else {
                continue;
            };
            let source_bundle = &function.ownership_provenance.bundles[source];
            if module.representations.entries[source_bundle.representation]
                .aggregate
                .is_none()
            {
                continue;
            }
            assert!(matches!(
                data.root,
                Loom::lir::provenance::BorrowRoot::OwnedAtom(_)
                    | Loom::lir::provenance::BorrowRoot::ExternalParameter { .. }
            ));
            assert!(
                function
                    .ownership_provenance
                    .atoms
                    .values()
                    .any(|atom| matches!(
                        atom.origin,
                        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed {
                            region: atom_region
                        } if atom_region == region
                    ))
            );
            found = true;
        }
    }
    assert!(
        found,
        "managed aggregate projection must create explicit borrowed provenance"
    );
}

#[test]
fn multiple_callable_capture_units_remain_adjacent_after_layout_sorting() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let layout = module
        .closure_planning
        .plans
        .values()
        .filter(|plan| {
            plan.captures.len() == 2
                && plan.captures.iter().all(|capture| {
                    module.representations.entries[capture.source_representation]
                        .kind
                        .callable_signature()
                        .is_some()
                })
        })
        .map(|plan| &module.closure_planning.layouts[plan.layout])
        .next()
        .expect("fixture must contain an environment with two callable captures");
    let fields = layout
        .fields
        .iter()
        .map(|field| {
            (
                module.representations.entries[field.representation].components[0],
                field.offset,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        fields,
        [
            (Loom::lir::types::LirType::FunctionRef, 0),
            (Loom::lir::types::LirType::EnvironmentRef, 8),
            (Loom::lir::types::LirType::FunctionRef, 16),
            (Loom::lir::types::LirType::EnvironmentRef, 24),
        ]
    );
    assert_eq!(layout.payload_size, 32);
    assert_eq!(layout.payload_alignment, 8);
}

#[test]
fn native_preflight_accepts_a_table_resident_classifier_indirect_aggregate() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let indirect = module
        .representations
        .entries
        .iter()
        .find_map(|(id, representation)| {
            (representation.aggregate.is_some()
                && representation.components.len() == 2
                && representation.passing == Loom::compiler::lowering_plan::PassingMode::Indirect)
                .then_some(id)
        })
        .expect("fixture must classify a two-component aggregate as indirect");
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert!(legal.representations[indirect].aggregate.is_some());
    assert_eq!(
        legal.representations[indirect].passing,
        Loom::compiler::lowering_plan::PassingMode::Indirect
    );
    assert!(
        legal.functions.values().all(|function| function
            .values
            .values()
            .all(|value| value.representation != indirect)),
        "the regression carrier must remain table-resident rather than materialized as native SSA"
    );
    native_jit::compile(legal).expect("classifier-authoritative table entry must pass preflight");
}

#[test]
fn native_preflight_still_rejects_a_materialized_indirect_value() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let indirect = module
        .representations
        .entries
        .iter()
        .find_map(|(id, representation)| {
            (representation.aggregate.is_some()
                && representation.components.len() == 2
                && representation.passing == Loom::compiler::lowering_plan::PassingMode::Indirect)
                .then_some(id)
        })
        .unwrap();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let value = legal
        .functions
        .values_mut()
        .flat_map(|function| function.values.values_mut())
        .find(|value| {
            matches!(
                value.kind,
                Loom::lir::backend_legal::BackendValueKind::Scalar(_)
            )
        })
        .expect("fixture must contain a materialized scalar value");
    value.representation = indirect;

    let error = native_jit::compile(legal)
        .err()
        .expect("materialized indirect value must fail native preflight");
    assert!(
        matches!(
            error,
            native_jit::NativeJitError::UnsupportedValueShape(ref message)
                if message.contains("requires indirect representation")
        ),
        "unexpected native preflight error: {error}"
    );
}

#[test]
fn native_preflight_keeps_callable_protocol_validation_strict() {
    #[derive(Clone, Copy)]
    enum Corruption {
        Indirect,
        Direct,
        SwappedComponents,
        MissingCallableIdentity,
    }

    for corruption in [
        Corruption::Indirect,
        Corruption::Direct,
        Corruption::SwappedComponents,
        Corruption::MissingCallableIdentity,
    ] {
        let module = lower("double_plus_one");
        let target = module.selected_target.clone();
        let mut legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        let callable = legal
            .representations
            .iter()
            .find_map(|(id, representation)| {
                representation
                    .kind
                    .callable_signature()
                    .is_some()
                    .then_some(id)
            })
            .expect("fixture must contain a semantic callable representation");
        match corruption {
            Corruption::Indirect => {
                legal.representations[callable].passing =
                    Loom::compiler::lowering_plan::PassingMode::Indirect;
            }
            Corruption::Direct => {
                legal.representations[callable].passing =
                    Loom::compiler::lowering_plan::PassingMode::Direct;
            }
            Corruption::SwappedComponents => {
                legal.representations[callable].components.swap(0, 1);
            }
            Corruption::MissingCallableIdentity => {
                legal.representations[callable].kind = Loom::lir::module::RepresentationKind::PLAIN;
            }
        }
        assert!(matches!(
            native_jit::compile(legal),
            Err(native_jit::NativeJitError::UnsupportedValueShape(_))
        ));
    }
}

#[test]
fn native_preflight_rejects_a_direct_pair_aggregate_without_a_direct_plan() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let aggregate = legal
        .representations
        .iter()
        .find_map(|(id, representation)| {
            (representation.aggregate.is_some()
                && representation.components.len() == 2
                && representation.passing == Loom::compiler::lowering_plan::PassingMode::Indirect)
                .then_some(id)
        })
        .unwrap();
    legal.representations[aggregate].passing =
        Loom::compiler::lowering_plan::PassingMode::DirectPair;

    let error = native_jit::compile(legal)
        .err()
        .expect("aggregate without a direct plan must fail native preflight");
    assert!(
        matches!(
            error,
            native_jit::NativeJitError::UnsupportedValueShape(ref message)
                if message.contains("lacks a memory map")
        ),
        "unexpected native preflight error: {error}"
    );
}

#[test]
fn ownership_phi_rejects_a_still_live_temporary_edge_owner() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let selector = module
        .functions
        .iter()
        .find(|(_, function)| function.name == "borrowed_join.selector")
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let function = &mut legal.functions[selector];
    let plan = &function.declared_edge_plans[0];
    let (temporary, retained_value) = plan
        .actions
        .iter()
        .find_map(|action| match action {
            Loom::lir::backend_legal::BackendDeclaredEdgeAction::PromoteBorrowToOwned {
                result_atom,
                retained_value,
                ..
            } => Some((*result_atom, *retained_value)),
            _ => None,
        })
        .unwrap();
    let destination = plan.destination;
    let entry = function.provenance_dataflow.block_entries[destination].unwrap();
    function.provenance_dataflow.frames[entry]
        .active
        .push(BackendOwnershipBinding {
            atom: temporary,
            value: retained_value,
        });

    let error = validate_backend_ownership_cfg(&legal).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("temporary edge-owned atom remains live")
    );
}

#[test]
fn jit_same_region_callable_join_has_no_rc_traffic() {
    let (module, factory, _, selector_factory, _, _, _) = lower_borrowed_callable_joins();
    let selector = module
        .functions
        .iter()
        .find(|(_, function)| function.name == "borrowed_join.same_selector")
        .map(|(function, _)| function)
        .unwrap();
    assert!(
        module.functions[selector]
            .ownership_provenance
            .edge_plans
            .is_empty(),
        "edge plans: {:#?}; regions: {:#?}",
        module.functions[selector].ownership_provenance.edge_plans,
        module.functions[selector].ownership_provenance.regions,
    );
    assert!(
        !module.functions[selector]
            .blocks
            .iter()
            .any(|(_, block)| matches!(
                block.origin,
                Loom::lir::function::BlockOrigin::OwnershipTrampoline { .. }
            ))
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert!(
        legal.functions[selector]
            .provenance_dataflow
            .edge_plans
            .iter()
            .all(|plan| plan.actions.is_empty())
    );
    let artifact = native_jit::compile(legal).unwrap();
    let left = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory trapped: {trap:?}"),
    };
    let right = match artifact
        .create_closure(factory, &[NativeScalar::I64(10)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory trapped: {trap:?}"),
    };
    let selector_closure = match artifact
        .create_closure_with_arguments(selector_factory, &[NativeArgument::Closure(&left)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("selector factory trapped: {trap:?}"),
    };
    for condition in [0_i64, 1_i64] {
        let before = artifact.runtime_state();
        assert_eq!(
            selector_closure
                .invoke(&[NativeScalar::I64(condition), NativeScalar::I64(3)])
                .unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
        );
        let after = artifact.runtime_state();
        assert!(
            !after.events[before.events.len()..]
                .iter()
                .any(|event| matches!(
                    event,
                    NormalizedOwnershipEvent::Retain { .. }
                        | NormalizedOwnershipEvent::Release { .. }
                        | NormalizedOwnershipEvent::TransferField { .. }
                ))
        );
    }
    drop(selector_closure);
    drop(left);
    drop(right);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_shared_callable_oom_precedes_retain_and_preserves_caller_roots() {
    let (module, factory, selector_factory, _, _, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let left = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("left factory trapped: {trap:?}"),
    };
    let right = match artifact
        .create_closure(factory, &[NativeScalar::I64(10)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("right factory trapped: {trap:?}"),
    };
    let before = artifact.runtime_state();

    artifact.fail_next_allocation();
    let outcome = artifact
        .create_closure_with_arguments(
            selector_factory,
            &[
                NativeArgument::Closure(&left),
                NativeArgument::Closure(&right),
            ],
        )
        .unwrap();
    assert!(matches!(
        outcome,
        NativeClosureOutcome::Trapped(NativeTrapCode::OutOfMemory)
    ));
    let after = artifact.runtime_state();
    let events = &after.events[before.events.len()..];
    assert!(!events.iter().any(|event| matches!(
        event,
        NormalizedOwnershipEvent::Allocate { .. }
            | NormalizedOwnershipEvent::Retain { .. }
            | NormalizedOwnershipEvent::TransferField { .. }
            | NormalizedOwnershipEvent::Release { .. }
    )));
    assert_eq!(after.live_objects, 2);
    assert_eq!(after.live_roots, 2);
    assert_eq!(
        left.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert_eq!(
        right.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(13)])
    );

    drop(left);
    drop(right);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_borrow_escape_retains_the_returned_callable() {
    let (mut malformed, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let projector = malformed
        .functions
        .iter()
        .find(|(_, function)| function.name == "borrowed_join.projector")
        .map(|(function, _)| function)
        .unwrap();
    let return_block = malformed.functions[projector]
        .blocks
        .iter()
        .find_map(|(block, data)| {
            matches!(
                data.terminator
                    .as_ref()
                    .map(|terminator| &terminator.operation),
                Some(Loom::lir::inst::Terminator::Return { .. })
            )
            .then_some(block)
        })
        .unwrap();
    let retained = match &malformed.functions[projector].blocks[return_block]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Loom::lir::inst::Terminator::Return { values } => values[0],
        _ => unreachable!(),
    };
    let borrowed = match malformed.functions[projector].values[retained].definition {
        ValueDefinition::OwnershipAlias { source, .. } => source,
        ref definition => panic!("projected return was not retained: {definition:?}"),
    };
    malformed.functions[projector].values[borrowed].representation =
        malformed.functions[projector].abi_signature.returns[0].representation;
    match &mut malformed.functions[projector].blocks[return_block]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        Loom::lir::inst::Terminator::Return { values } => values[0] = borrowed,
        _ => unreachable!(),
    }
    let error = OwnershipValidatedLirModule::validate(malformed)
        .err()
        .expect("unretained borrow escape must fail ownership validation");
    let diagnostic = format!("{error:#}");
    assert!(
        diagnostic.contains("return in block") && diagnostic.contains("has invalid atom"),
        "unexpected validation error: {diagnostic}"
    );

    let (module, factory, _, _, projector_factory, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let before_inner = artifact.runtime_state();
    let inner = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("inner factory trapped: {trap:?}"),
    };
    let after_inner = artifact.runtime_state();
    let inner_object = after_inner.events[before_inner.events.len()..]
        .iter()
        .find_map(|event| match event {
            NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
            _ => None,
        })
        .unwrap();
    let outer = match artifact
        .create_closure_with_arguments(projector_factory, &[NativeArgument::Closure(&inner)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("projector factory trapped: {trap:?}"),
    };
    let before_projection = artifact.runtime_state();
    let returned = match outer.invoke_closure(&[NativeScalar::I64(0)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("projection trapped: {trap:?}"),
    };
    let after_projection = artifact.runtime_state();
    let projection_events = &after_projection.events[before_projection.events.len()..];
    assert_eq!(
        projection_events
            .iter()
            .filter(|event| matches!(
                event,
                NormalizedOwnershipEvent::Retain { object } if *object == inner_object
            ))
            .count(),
        1
    );

    drop(outer);
    drop(inner);
    assert_eq!(
        returned.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert_eq!(artifact.runtime_state().live_objects, 1);
    assert_eq!(artifact.runtime_state().live_roots, 1);
    drop(returned);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_large_cleanup_pad_releases_eight_dynamic_operands_in_order() {
    let (module, factory, _, _, _, cleanup, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let division = legal.functions[cleanup]
        .instructions
        .iter()
        .find_map(|(instruction, data)| {
            matches!(data.operation, BackendInstruction::IDivChecked { .. }).then_some(instruction)
        })
        .unwrap();
    let binding = legal.functions[cleanup]
        .provenance_dataflow
        .instruction_cleanup[division]
        .as_ref()
        .unwrap();
    assert_eq!(binding.operands.len(), 8);
    assert_eq!(
        legal.functions[cleanup].provenance_dataflow.cleanup_plans[binding.plan]
            .actions
            .len(),
        8
    );
    let artifact = native_jit::compile(legal).unwrap();
    let mut roots = Vec::new();
    let mut objects = Vec::new();
    for captured in 0..8_i64 {
        let before = artifact.runtime_state();
        let root = match artifact
            .create_closure(factory, &[NativeScalar::I64(captured)])
            .unwrap()
        {
            NativeClosureOutcome::Returned(closure) => closure,
            NativeClosureOutcome::Trapped(trap) => panic!("factory trapped: {trap:?}"),
        };
        let after = artifact.runtime_state();
        objects.push(
            after.events[before.events.len()..]
                .iter()
                .find_map(|event| match event {
                    NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
                    _ => None,
                })
                .unwrap(),
        );
        roots.push(root);
    }

    for reverse in [false, true] {
        let before = artifact.runtime_state();
        let arguments = if reverse {
            roots
                .iter()
                .rev()
                .map(NativeArgument::Closure)
                .collect::<Vec<_>>()
        } else {
            roots
                .iter()
                .map(NativeArgument::Closure)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            artifact.invoke_with_arguments(cleanup, &arguments).unwrap(),
            ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
        );
        let after = artifact.runtime_state();
        let events = &after.events[before.events.len()..];
        let retains = events
            .iter()
            .filter_map(|event| match event {
                NormalizedOwnershipEvent::Retain { object } => Some(*object),
                _ => None,
            })
            .collect::<Vec<_>>();
        let releases = events
            .iter()
            .filter_map(|event| match event {
                NormalizedOwnershipEvent::Release { object } => Some(*object),
                _ => None,
            })
            .collect::<Vec<_>>();
        let expected = if reverse {
            objects.iter().copied().rev().collect::<Vec<_>>()
        } else {
            objects.clone()
        };
        assert_eq!(retains, expected);
        assert_eq!(releases, expected.iter().copied().rev().collect::<Vec<_>>());
        assert!(!events.iter().any(|event| matches!(
            event,
            NormalizedOwnershipEvent::Allocate { .. }
                | NormalizedOwnershipEvent::TransferField { .. }
                | NormalizedOwnershipEvent::Free { .. }
        )));
        assert_eq!(after.live_objects, 8);
        assert_eq!(after.live_roots, 8);
    }

    let audit = artifact.audit(cleanup).unwrap();
    assert_eq!(audit.max_cleanup_operands, 8);
    assert_eq!(audit.cleanup_releases, 8);
    assert_eq!(audit.cleanup_landing_pads, 1);
    assert_eq!(audit.cold_cleanup_blocks, 1);
    drop(roots);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(artifact.runtime_state().live_roots, 0);
}

#[test]
fn jit_loop_owned_callable_has_zero_reference_count_drift() {
    let (module, factory, _, _, _, _, loop_owner) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let loop_function = &legal.functions[loop_owner];
    let move_plan = loop_function
        .declared_edge_plans
        .iter()
        .find(|plan| {
            plan.actions.iter().any(|action| {
                matches!(
                    action,
                    Loom::lir::backend_legal::BackendDeclaredEdgeAction::MoveOwnedIntoPhi { .. }
                )
            })
        })
        .unwrap();
    let phis = move_plan
        .actions
        .iter()
        .filter_map(|action| match action {
            Loom::lir::backend_legal::BackendDeclaredEdgeAction::MoveOwnedIntoPhi {
                result_phi,
                ..
            } => Some(*result_phi),
            _ => None,
        })
        .collect::<Vec<_>>();
    let header_entry = loop_function.provenance_dataflow.block_entries[move_plan.destination]
        .map(|frame| &loop_function.provenance_dataflow.frames[frame])
        .unwrap();
    assert_eq!(header_entry.active.len(), 2);
    assert!(
        header_entry
            .active
            .iter()
            .all(|binding| phis.contains(&binding.atom))
    );
    assert!(
        loop_function
            .provenance_dataflow
            .frames
            .values()
            .all(|frame| frame.active.len() <= 2)
    );

    let artifact = native_jit::compile(legal).unwrap();
    let before_root = artifact.runtime_state();
    let root = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory trapped: {trap:?}"),
    };
    let after_root = artifact.runtime_state();
    let object = after_root.events[before_root.events.len()..]
        .iter()
        .find_map(|event| match event {
            NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
            _ => None,
        })
        .unwrap();
    let before_loop = artifact.runtime_state();
    assert_eq!(
        artifact
            .invoke_with_arguments(
                loop_owner,
                &[
                    NativeArgument::Closure(&root),
                    NativeArgument::Closure(&root),
                    NativeArgument::Scalar(NativeScalar::I64(256)),
                ],
            )
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(0)])
    );
    let after_loop = artifact.runtime_state();
    let events = &after_loop.events[before_loop.events.len()..];
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(
                event,
                NormalizedOwnershipEvent::Retain { object: retained } if *retained == object
            ))
            .count(),
        2
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(
                event,
                NormalizedOwnershipEvent::Release { object: released } if *released == object
            ))
            .count(),
        2
    );
    assert!(!events.iter().any(|event| matches!(
        event,
        NormalizedOwnershipEvent::Allocate { .. }
            | NormalizedOwnershipEvent::TransferField { .. }
            | NormalizedOwnershipEvent::Free { .. }
    )));
    assert_eq!(after_loop.live_objects, 1);
    assert_eq!(after_loop.live_roots, 1);
    let audit = artifact.audit(loop_owner).unwrap();
    assert_eq!(audit.backward_edges, 1);
    assert_eq!(audit.retains, 2);
    assert_eq!(audit.releases, 2);
    assert_eq!(
        root.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(root);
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
        BackendInstruction::IDivChecked {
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
fn jit_generic_static_callable_capture_has_immortal_provenance_and_no_field_rc() {
    let (module, increment_factory, wrapper_factory) = lower_static_callable_capture();
    let wrapper_definition = module.functions[wrapper_factory].source_def_id().unwrap();
    let wrapper_plan = module
        .closure_planning
        .plans
        .iter()
        .find(|(_, plan)| plan.owner == wrapper_definition)
        .map(|(_, plan)| plan)
        .expect("generic static wrapper must have a closure plan");
    assert_eq!(wrapper_plan.captures.len(), 1);
    assert_eq!(
        wrapper_plan.captures[0].mode,
        Loom::compiler::closure_plan::CaptureMode::Copy
    );
    assert!(
        wrapper_plan.captures[0]
            .components
            .iter()
            .all(|component| { component.ownership == Loom::lir::types::FieldOwnership::Trivial })
    );
    assert!(
        module
            .closure_planning
            .drop_plan(wrapper_plan.layout)
            .is_none_or(|drop_plan| drop_plan.actions.is_empty())
    );

    let entry = module.functions[wrapper_factory].entry_block.unwrap();
    let callable_parameters = module.functions[wrapper_factory].blocks[entry]
        .params
        .iter()
        .copied()
        .filter(|value| {
            module.representations.entries
                [module.functions[wrapper_factory].values[*value].representation]
                .kind
                .callable_signature()
                .is_some()
        })
        .collect::<Vec<_>>();
    assert!(!callable_parameters.is_empty());
    let immortal = module.functions[wrapper_factory]
        .ownership_provenance
        .immortal_static();
    assert!(callable_parameters.iter().all(|value| {
        module.functions[wrapper_factory].values[*value].ownership
            == Loom::lir::function::ValueOwnership::Static
            && module.functions[wrapper_factory].values[*value]
                .ownership_atom
                .expand()
                == Some(immortal)
    }));

    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let increment = match artifact.create_closure(increment_factory, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("increment factory trapped: {trap:?}"),
    };
    assert_eq!(
        increment.disposition(),
        NativeRootDisposition::ImmortalStatic
    );
    let wrapper = match artifact
        .create_closure_with_arguments(wrapper_factory, &[NativeArgument::Closure(&increment)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("static wrapper trapped: {trap:?}"),
    };
    assert_eq!(wrapper.disposition(), NativeRootDisposition::OwnedRcHeap);
    assert!(matches!(
        artifact.create_closure_with_arguments(
            wrapper_factory,
            &[NativeArgument::Closure(&wrapper)],
        ),
        Err(native_jit::NativeJitError::InvalidInvocation(message))
            if message.contains("requires an immortal callable")
    ));
    assert_eq!(
        wrapper.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(4)])
    );
    drop(wrapper);
    drop(increment);

    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Allocate { .. }))
            .count(),
        1
    );
    assert!(state.events.iter().all(|event| !matches!(
        event,
        NormalizedOwnershipEvent::Retain { .. }
            | NormalizedOwnershipEvent::TransferField { .. }
            | NormalizedOwnershipEvent::ReleaseField { .. }
    )));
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
                matches!(
                    instruction.operation,
                    BackendInstruction::IDivChecked { .. }
                )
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

    assert_stale_native_cleanup_authority_rejected(legal);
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
        BackendInstruction::IDivChecked {
            lhs: base_one,
            rhs: base_zero,
        },
        counter,
    );
    let (step_one_inst, step_one) =
        append_backend_instruction(function, BackendInstruction::IConst { value: 1 }, counter);
    let (decrement_inst, decremented) = append_backend_instruction(
        function,
        BackendInstruction::ISubWrapping {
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
    assert_stale_native_cleanup_authority_rejected(legal);
}

#[test]
fn jit_signed_comparison_matches_interpreter() {
    let (artifact, entry) = differential(
        "native_less_than",
        &[vec![-1], vec![0], vec![7]],
        &[1, 0, 0],
    );
    let clif = artifact.clif(entry).unwrap();
    assert!(clif.contains("slt"), "{clif}");
}

#[test]
fn jit_apply_immediately_uses_one_fixed_stack_environment() {
    let (module, caller) = lower_apply_immediately(false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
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
    let mut interpreter = Interpreter::validate(&module).unwrap();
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

fn runtime_equality_dictionary_module() -> (
    LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    use Loom::pcg::callable_signature::{CallableEntrySignature, SemanticObject};

    let mut module = LirModule::new();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.borrowed_environment;
    let provenance = SourceAnchor::default();

    let equality_abi = AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: environment_representation,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::Bool,
            representation: bool_representation,
            ownership: ResultOwnership::Trivial,
        }],
    };
    let equality_abi_id = module.abi_signatures.push(equality_abi.clone());
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            i64_object, i64_object
        ]));
    let bool_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Bool);
    let equality_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair_object,
        codomain: bool_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module
        .callable_signatures
        .resolve(equality_signature, equality_abi_id)
        .unwrap();
    let mut representation_builder = module.representations.to_builder();
    let callable_representation = representation_builder
        .push_callable(equality_signature, module.selected_target.layout())
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();

    let mut thunk = LirFunction::new_declared(
        DefId::from_u32(0),
        "__dict_thunk_i64_eq".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        equality_abi,
        provenance.clone(),
    );
    thunk.mark_closure_helper(DefId::from_u32(0));
    {
        let mut builder = LirFunctionBuilder::new(&mut thunk);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let environment = builder.append_block_parameter(
            entry,
            environment_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        assert_eq!(
            builder
                .annotate_declared_borrowed_entry_parameter(entry, 0)
                .unwrap(),
            environment
        );
        builder.set_environment_origin(environment, Some(NativeEnvironmentOrigin::ImmortalStatic));
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let equal = builder.append_instruction(
            entry,
            Instruction::ICmp {
                cond: IntCondition::Eq,
                lhs: left,
                rhs: right,
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![equal],
                },
                provenance.clone(),
            )
            .unwrap();
    }
    let thunk_id = module.functions.push(thunk);

    let schema = DictionarySchemaId::from_u32(0);
    let actual_schema = module.dictionary_layouts.push(DictionaryLayout {
        schema,
        methods: Box::new([DictionaryMethodMapping {
            theory_operation: 0,
            logical_ordinal: 0,
            unit_ordinal: 0,
            callable_representation,
            unit_offset: 0,
            function_offset: 0,
            environment_offset: module.selected_target.layout().pointer_size,
        }]),
        values: Box::new([]),
        size: module.selected_target.layout().pointer_size * 2,
        alignment: module.selected_target.layout().pointer_alignment,
        target: module.selected_target.compact_fingerprint(),
    });
    assert_eq!(schema, actual_schema);
    let mut representation_builder = module.representations.to_builder();
    representation_builder
        .push_dictionary(
            schema,
            Loom::lir::module::OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    let dictionary_representation = representation_builder
        .push_dictionary(
            schema,
            Loom::lir::module::OwnershipClass::BorrowableReference,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();
    let dictionary = module
        .static_dictionaries
        .entries
        .push(MaterializedStaticDictionary {
            layout: schema,
            methods: Box::new([MaterializedStaticDictionaryMethod {
                theory_operation: 0,
                function: thunk_id,
                function_offset: 0,
                environment_offset: module.selected_target.layout().pointer_size,
            }]),
            values_i64: Box::new([]),
            size: module.selected_target.layout().pointer_size * 2,
            alignment: module.selected_target.layout().pointer_alignment,
        });

    let caller_abi = AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: dictionary_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::Bool,
            representation: bool_representation,
            ownership: ResultOwnership::Trivial,
        }],
    };
    let mut caller = LirFunction::new_declared(
        DefId::from_u32(1),
        "dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        caller_abi.clone(),
        provenance.clone(),
    );
    let dictionary_parameter;
    let projected_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut caller);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        dictionary_parameter = builder.append_block_parameter(
            entry,
            dictionary_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: dictionary_parameter,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::FunctionLifetimeReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(
            method[1],
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        projected_environment = method[1];
        let result = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee: method[0],
                signature: equality_abi_id,
                arguments: smallvec::smallvec![method[1], left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance.clone(),
            )
            .unwrap();
    }
    let parent_region = match caller.ownership_provenance.atoms
        [caller.values[dictionary_parameter].ownership_atom.unwrap()]
    .origin
    {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("dictionary parameter has unexpected atom origin: {origin:?}"),
    };
    let method_atom = caller.ownership_provenance.create_borrowed_atom(
        environment_representation,
        Loom::lir::provenance::BorrowRoot::ExternalParameter { parameter: 0 },
        Some(parent_region),
        Loom::lir::provenance::BorrowOrigin::Parameter { parameter: 0 },
    );
    caller.values[projected_environment].ownership_atom = Some(method_atom).into();
    let dynamic_caller = module.functions.push(caller);

    let mut wrapper = LirFunction::new_declared(
        DefId::from_u32(2),
        "static_to_dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: caller_abi.params[1..].iter().cloned().collect(),
            returns: caller_abi.returns.clone(),
        },
        provenance.clone(),
    );
    let dictionary_ref;
    {
        let mut builder = LirFunctionBuilder::new(&mut wrapper);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        dictionary_ref = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef { dictionary },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(dictionary_ref, ValueOwnership::Static);
        builder.set_environment_origin(
            dictionary_ref,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let result = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: dynamic_caller,
                args: smallvec::smallvec![dictionary_ref, left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    wrapper.values[dictionary_ref].ownership_atom =
        Some(wrapper.ownership_provenance.immortal_static()).into();
    let wrapper = module.functions.push(wrapper);
    module.entry_point = Some(wrapper);
    (module, wrapper, dynamic_caller)
}

fn install_equivalent_dictionary_schema(
    module: &mut LirModule,
) -> (
    DictionarySchemaId,
    Loom::compiler::lowering_plan::RepresentationId,
) {
    let source_schema = DictionarySchemaId::from_u32(0);
    let schema = DictionarySchemaId::from_u32(module.dictionary_layouts.len() as u32);
    let mut layout = module.dictionary_layouts[source_schema].clone();
    layout.schema = schema;
    assert_eq!(module.dictionary_layouts.push(layout), schema);
    let mut representations = module.representations.to_builder();
    let representation = representations
        .push_dictionary(
            schema,
            Loom::lir::module::OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representations.freeze().unwrap();
    (schema, representation)
}

fn append_dictionary_join(
    module: &mut LirModule,
    source_representation: Loom::compiler::lowering_plan::RepresentationId,
    target_representation: Loom::compiler::lowering_plan::RepresentationId,
    definition: u32,
) {
    let provenance = SourceAnchor::default();
    let mut function = LirFunction::new_declared(
        DefId::from_u32(definition),
        format!("dictionary_join_{definition}"),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: source_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: smallvec::smallvec![],
        },
        provenance.clone(),
    );
    let source;
    let joined;
    {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        source = builder.append_block_parameter(
            entry,
            source_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        let join = builder.create_block();
        joined = builder.append_block_parameter(
            join,
            target_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder.set_value_ownership(
            joined,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Jump {
                    target: join,
                    args: smallvec::smallvec![source],
                },
                provenance.clone(),
            )
            .unwrap();
        builder
            .terminate(
                join,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![],
                },
                provenance,
            )
            .unwrap();
    }
    let source_atom = function.values[source].ownership_atom.unwrap();
    let source_region = match function.ownership_provenance.atoms[source_atom].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("dictionary parameter has unexpected atom origin: {origin:?}"),
    };
    let joined_atom = function
        .ownership_provenance
        .create_borrowed_atom_for_region(target_representation, source_region);
    function.values[joined].ownership_atom = Some(joined_atom).into();
    module.functions.push(function);
}

#[test]
fn dictionary_schema_authority_rejects_wrong_static_reference_and_method_load() {
    let (mut module, wrapper, _) = runtime_equality_dictionary_module();
    let (other_schema, other_representation) = install_equivalent_dictionary_schema(&mut module);
    let static_result = module.functions[wrapper]
        .instructions
        .values()
        .find_map(|instruction| {
            matches!(
                instruction.operation,
                Instruction::StaticDictionaryRef { .. }
            )
            .then_some(instruction.results[0])
        })
        .unwrap();
    module.functions[wrapper].values[static_result].representation = other_representation;
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("static dictionary result has the wrong schema representation"),
        "{error}"
    );

    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let (other_schema_again, _) = install_equivalent_dictionary_schema(&mut module);
    assert_eq!(other_schema, other_schema_again);
    let instruction = module.functions[dynamic_caller]
        .instructions
        .values_mut()
        .find(|instruction| {
            matches!(
                instruction.operation,
                Instruction::LoadDictionaryMethod { .. }
            )
        })
        .unwrap();
    let Instruction::LoadDictionaryMethod { schema, .. } = &mut instruction.operation else {
        unreachable!()
    };
    *schema = other_schema;
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("dictionary method load schema disagrees with its value"),
        "{error}"
    );
}

#[test]
fn dictionary_schema_authority_rejects_cross_schema_call_and_join() {
    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let (other_schema, other_representation) = install_equivalent_dictionary_schema(&mut module);
    module.functions[dynamic_caller].abi_signature.params[0].representation = other_representation;
    let entry = module.functions[dynamic_caller].entry_block.unwrap();
    let parameter = module.functions[dynamic_caller].blocks[entry].params[0];
    module.functions[dynamic_caller].values[parameter].representation = other_representation;
    let instruction = module.functions[dynamic_caller]
        .instructions
        .values_mut()
        .find(|instruction| {
            matches!(
                instruction.operation,
                Instruction::LoadDictionaryMethod { .. }
            )
        })
        .unwrap();
    let Instruction::LoadDictionaryMethod { schema, .. } = &mut instruction.operation else {
        unreachable!()
    };
    *schema = other_schema;
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("static call") && error.contains("representation"),
        "{error}"
    );

    let (mut module, _, _) = runtime_equality_dictionary_module();
    let source = borrowed_dictionary_representation(&module, DictionarySchemaId::from_u32(0));
    append_dictionary_join(&mut module, source, source, 90);
    Loom::lir::validator::LirValidator::validate(&module).unwrap();

    let (mut module, _, _) = runtime_equality_dictionary_module();
    let source = borrowed_dictionary_representation(&module, DictionarySchemaId::from_u32(0));
    let (other_schema, _) = install_equivalent_dictionary_schema(&mut module);
    let mut representations = module.representations.to_builder();
    let other = representations
        .push_dictionary(
            other_schema,
            Loom::lir::module::OwnershipClass::BorrowableReference,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representations.freeze().unwrap();
    append_dictionary_join(&mut module, source, other, 91);
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(error.contains("has representation"));
}

fn append_mismatched_dictionary_publication(module: &mut LirModule, heap: bool) {
    use Loom::lir::ids::DictionaryCleanupPlanId;

    let schema = DictionarySchemaId::from_u32(0);
    let source = managed_dictionary_representation(module, schema);
    let (_, other) = install_equivalent_dictionary_schema(module);
    let cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([]),
        });
    assert_eq!(cleanup, DictionaryCleanupPlanId::from_u32(0));
    let provenance = SourceAnchor::default();
    let mut function = LirFunction::new_declared(
        DefId::from_u32(if heap { 93 } else { 92 }),
        if heap {
            "mismatched_heap_dictionary_publication".into()
        } else {
            "mismatched_stack_dictionary_publication".into()
        },
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![],
            returns: smallvec::smallvec![],
        },
        provenance.clone(),
    );
    {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let raw = if heap {
            builder.append_instruction(
                entry,
                Instruction::AllocateHeapDictionary { schema, cleanup },
                &[source],
                &[LirType::EnvironmentRef],
                provenance.clone(),
            )[0]
        } else {
            builder.append_instruction(
                entry,
                Instruction::BeginStackDictionary {
                    slot: StackDictionarySlot::from_u32(0),
                    schema,
                    cleanup,
                },
                &[source],
                &[LirType::EnvironmentRef],
                provenance.clone(),
            )[0]
        };
        let operation = if heap {
            Instruction::PublishHeapDictionary { raw }
        } else {
            Instruction::PublishStackDictionary {
                raw,
                slot: StackDictionarySlot::from_u32(0),
            }
        };
        builder.append_instruction(
            entry,
            operation,
            &[other],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![],
                },
                provenance,
            )
            .unwrap();
    }
    module.functions.push(function);
}

#[test]
fn dictionary_publication_cannot_change_stack_or_heap_schema() {
    let (mut module, _, _) = runtime_equality_dictionary_module();
    append_mismatched_dictionary_publication(&mut module, false);
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("dictionary publication changes or loses schema"),
        "{error}"
    );

    let (mut module, _, _) = runtime_equality_dictionary_module();
    append_mismatched_dictionary_publication(&mut module, true);
    let error = Loom::lir::validator::LirValidator::validate(&module)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("dictionary publication changes or loses schema"),
        "{error}"
    );
}

fn dictionary_borrow_retain_fixture(mismatch_borrow: bool, mismatch_retain: bool) -> LirModule {
    let (mut module, _, _) = runtime_equality_dictionary_module();
    let schema = DictionarySchemaId::from_u32(0);
    let (other_schema, other_managed) = install_equivalent_dictionary_schema(&mut module);
    let mut representations = module.representations.to_builder();
    let borrowed = representations
        .push_dictionary(
            schema,
            Loom::lir::module::OwnershipClass::BorrowableReference,
            module.selected_target.layout(),
        )
        .unwrap();
    let other_borrowed = representations
        .push_dictionary(
            other_schema,
            Loom::lir::module::OwnershipClass::BorrowableReference,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representations.freeze().unwrap();
    let managed = managed_dictionary_representation(&module, schema);
    let provenance = SourceAnchor::default();
    let mut function = LirFunction::new_declared(
        DefId::from_u32(94),
        "dictionary_borrow_retain".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: smallvec::smallvec![],
        },
        provenance.clone(),
    );
    let parameter;
    let projected;
    let retained;
    {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        parameter = builder.append_block_parameter(
            entry,
            borrowed,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        projected = builder.append_instruction(
            entry,
            Instruction::BorrowProjection { value: parameter },
            &[if mismatch_borrow {
                other_borrowed
            } else {
                borrowed
            }],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            projected,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        retained = builder.append_instruction(
            entry,
            Instruction::Retain { value: projected },
            &[if mismatch_retain {
                other_managed
            } else {
                managed
            }],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::Release { value: retained },
            &[],
            &[],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![],
                },
                provenance,
            )
            .unwrap();
    }
    let parent_region = match function.ownership_provenance.atoms
        [function.values[parameter].ownership_atom.unwrap()]
    .origin
    {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("dictionary parameter has unexpected atom origin: {origin:?}"),
    };
    let projected_atom = function.ownership_provenance.create_borrowed_atom(
        function.values[projected].representation,
        Loom::lir::provenance::BorrowRoot::ExternalParameter { parameter: 0 },
        Some(parent_region),
        Loom::lir::provenance::BorrowOrigin::Parameter { parameter: 0 },
    );
    function.values[projected].ownership_atom = Some(projected_atom).into();
    let retained_atom = function.ownership_provenance.create_owned_atom(
        function.values[retained].representation,
        Loom::lir::provenance::OwnershipAtomSource::Retain,
    );
    function.values[retained].ownership_atom = Some(retained_atom).into();
    function.ownership_provenance.record_bundle(
        smallvec::smallvec![retained],
        function.values[retained].representation,
        Some(retained_atom),
    );
    module.functions.push(function);
    module
}

#[test]
fn dictionary_borrow_and_retain_preserve_schema_identity() {
    Loom::lir::validator::LirValidator::validate(&dictionary_borrow_retain_fixture(false, false))
        .unwrap();
    for module in [
        dictionary_borrow_retain_fixture(true, false),
        dictionary_borrow_retain_fixture(false, true),
    ] {
        let error = Loom::lir::validator::LirValidator::validate(&module)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("borrow/retain changed dictionary schema"),
            "{error}"
        );
    }
}

#[test]
fn static_dictionary_drives_borrowed_dynamic_equality_with_exact_dispatch_shape() {
    let (module, caller, dynamic_caller) = runtime_equality_dictionary_module();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(7), RuntimeValue::I64(7)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(1)]
    );
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(7), RuntimeValue::I64(8)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(0)]
    );

    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact
            .invoke(caller, &[NativeScalar::I64(7), NativeScalar::I64(7)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::Bool(true)])
    );
    assert_eq!(
        artifact
            .invoke(caller, &[NativeScalar::I64(7), NativeScalar::I64(8)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::Bool(false)])
    );
    let wrapper_audit = artifact.audit(caller).unwrap();
    assert_eq!(wrapper_audit.static_dictionary_references, 1);
    assert_eq!(wrapper_audit.static_calls, 1);
    let audit = artifact.audit(dynamic_caller).unwrap();
    assert_eq!(audit.static_dictionary_references, 0);
    assert_eq!(audit.dictionary_bundle_projections, 1);
    assert_eq!(audit.dictionary_component_loads, 2);
    assert_eq!(audit.indirect_calls, 1);
    assert_eq!(audit.static_calls, 0);
    assert_eq!(audit.heap_allocations, 0);
    assert_eq!(audit.retains, 0);
    assert_eq!(audit.releases, 0);
}

#[test]
fn stack_dictionary_is_published_dispatched_destroyed_and_ended_once() {
    use Loom::lir::ids::{DictionaryCleanupPlanId, StaticDictionaryId};

    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let schema = DictionarySchemaId::from_u32(0);
    let method_signature = module.functions[dynamic_caller]
        .instructions
        .values()
        .find_map(|instruction| match instruction.operation {
            Instruction::CallIndirect { signature, .. } => Some(signature),
            _ => None,
        })
        .unwrap();
    let cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([]),
        });
    assert_eq!(cleanup, DictionaryCleanupPlanId::from_u32(0));
    let definition = DefId::from_u32(50);
    let slot = StackDictionarySlot::from_u32(0);
    let provenance = SourceAnchor::default();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let borrowed_environment_representation = module.representations.builtins.borrowed_environment;
    let dictionary_representation = managed_dictionary_representation(&module, schema);
    let borrowed_dictionary_representation = borrowed_dictionary_representation(&module, schema);
    let mut function = LirFunction::new_declared(
        definition,
        "stack_dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::Bool,
                representation: bool_representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let raw;
    let dictionary;
    let method_environment;
    let static_dictionary;
    let static_method_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        static_dictionary = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef {
                dictionary: StaticDictionaryId::from_u32(0),
            },
            &[borrowed_dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(static_dictionary, ValueOwnership::Static);
        builder.set_environment_origin(
            static_dictionary,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let static_method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: static_dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[function_representation, borrowed_environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(static_method[1], ValueOwnership::Static);
        builder.set_environment_origin(
            static_method[1],
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        static_method_environment = static_method[1];
        raw = builder.append_instruction(
            entry,
            Instruction::BeginStackDictionary {
                slot,
                schema,
                cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw,
                method: 0,
                function: static_method[0],
                environment: static_method[1],
                ownership: DictionaryMethodEnvironmentOwnership::Immortal,
            },
            &[],
            &[],
            provenance.clone(),
        );
        dictionary = builder.append_instruction(
            entry,
            Instruction::PublishStackDictionary { raw, slot },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            dictionary,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        let method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            },
            &[function_representation, borrowed_environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(
            method[1],
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        method_environment = method[1];
        let result = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee: method[0],
                signature: method_signature,
                arguments: smallvec::smallvec![method[1], left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::DestroyStackDictionary {
                dictionary,
                cleanup,
            },
            &[],
            &[],
            provenance.clone(),
        );
        builder.append_instruction(
            entry,
            Instruction::EndStackDictionaryLifetime { slot },
            &[],
            &[],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    let immortal = function.ownership_provenance.immortal_static();
    function.values[static_dictionary].ownership_atom = Some(immortal).into();
    function.values[static_method_environment].ownership_atom = Some(immortal).into();
    let raw_bundle = function.ownership_provenance.record_bundle(
        smallvec::smallvec![raw],
        dictionary_representation,
        None,
    );
    let raw_atom = function
        .ownership_provenance
        .create_projection_borrowed_atom(
            dictionary_representation,
            Loom::lir::provenance::BorrowRoot::StackDictionary {
                owner: definition,
                slot,
            },
            None,
            raw_bundle,
            0,
        );
    function.values[raw].ownership_atom = Some(raw_atom).into();
    function.ownership_provenance.bundles[raw_bundle].ownership_atom = Some(raw_atom).into();
    function.ownership_provenance.bundles[raw_bundle].field_atoms[0] = Some(raw_atom).into();
    let raw_region = match function.ownership_provenance.atoms[raw_atom].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("stack dictionary has unexpected atom origin: {origin:?}"),
    };
    let dictionary_atom = function
        .ownership_provenance
        .create_borrowed_atom_for_region(dictionary_representation, raw_region);
    function.values[dictionary].ownership_atom = Some(dictionary_atom).into();
    let dictionary_bundle = function.ownership_provenance.record_bundle(
        smallvec::smallvec![dictionary],
        dictionary_representation,
        Some(dictionary_atom),
    );
    let method_atom = function
        .ownership_provenance
        .create_projection_borrowed_atom(
            borrowed_environment_representation,
            Loom::lir::provenance::BorrowRoot::StackDictionary {
                owner: definition,
                slot,
            },
            Some(raw_region),
            dictionary_bundle,
            0,
        );
    function.values[method_environment].ownership_atom = Some(method_atom).into();
    let function = module.functions.push(function);
    module.entry_point = Some(function);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact
            .invoke(function, &[NativeScalar::I64(11), NativeScalar::I64(11)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::Bool(true)])
    );
    let audit = artifact.audit(function).unwrap();
    assert_eq!(audit.fixed_dictionary_slots, 1);
    assert_eq!(audit.stack_dictionary_begins, 1);
    assert_eq!(audit.dictionary_method_stores, 1);
    assert_eq!(audit.stack_dictionary_publications, 1);
    assert_eq!(audit.stack_dictionary_destructions, 1);
    assert_eq!(audit.stack_dictionary_ends, 1);
    assert_eq!(audit.dictionary_field_releases, 0);
    assert_eq!(audit.dictionary_bundle_projections, 2);
    assert_eq!(audit.indirect_calls, 1);
}

#[test]
fn heap_dictionary_uses_descriptor_publication_drop_glue_and_oom_firewall() {
    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let schema = DictionarySchemaId::from_u32(0);
    let cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([]),
        });
    let provenance = SourceAnchor::default();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.borrowed_environment;
    let dictionary_representation = managed_dictionary_representation(&module, schema);
    let borrowed_dictionary_representation = borrowed_dictionary_representation(&module, schema);
    let definition = DefId::from_u32(51);
    let mut wrapper = LirFunction::new_declared(
        definition,
        "heap_dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::Bool,
                representation: bool_representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let dictionary;
    let dictionary_borrow;
    let static_dictionary;
    let static_method_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut wrapper);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        static_dictionary = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef {
                dictionary: Loom::lir::ids::StaticDictionaryId::from_u32(0),
            },
            &[borrowed_dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(static_dictionary, ValueOwnership::Static);
        builder.set_environment_origin(
            static_dictionary,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let static_method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: static_dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(static_method[1], ValueOwnership::Static);
        builder.set_environment_origin(
            static_method[1],
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        static_method_environment = static_method[1];
        let raw = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary { schema, cleanup },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw,
                method: 0,
                function: static_method[0],
                environment: static_method[1],
                ownership: DictionaryMethodEnvironmentOwnership::Immortal,
            },
            &[],
            &[],
            provenance.clone(),
        );
        dictionary = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary { raw },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            dictionary,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(dictionary, Some(NativeEnvironmentOrigin::RcHeap));
        dictionary_borrow = builder.append_instruction(
            entry,
            Instruction::BorrowProjection { value: dictionary },
            &[borrowed_dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            dictionary_borrow,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.set_environment_origin(dictionary_borrow, Some(NativeEnvironmentOrigin::RcHeap));
        let result = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: dynamic_caller,
                args: smallvec::smallvec![dictionary_borrow, left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::Release { value: dictionary },
            &[],
            &[],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    let dictionary_atom = wrapper.ownership_provenance.create_owned_atom(
        dictionary_representation,
        Loom::lir::provenance::OwnershipAtomSource::CallResult,
    );
    wrapper.values[dictionary].ownership_atom = Some(dictionary_atom).into();
    let dictionary_bundle = wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![dictionary],
        dictionary_representation,
        Some(dictionary_atom),
    );
    let dictionary_borrow_atom = wrapper
        .ownership_provenance
        .create_projection_borrowed_atom(
            borrowed_dictionary_representation,
            Loom::lir::provenance::BorrowRoot::OwnedAtom(dictionary_atom),
            None,
            dictionary_bundle,
            0,
        );
    wrapper.values[dictionary_borrow].ownership_atom = Some(dictionary_borrow_atom).into();
    let immortal = wrapper.ownership_provenance.immortal_static();
    wrapper.values[static_dictionary].ownership_atom = Some(immortal).into();
    wrapper.values[static_method_environment].ownership_atom = Some(immortal).into();
    let wrapper = module.functions.push(wrapper);
    module.entry_point = Some(wrapper);
    Loom::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_eq!(legal.dictionary_descriptors.len(), 1);
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact
            .invoke(wrapper, &[NativeScalar::I64(17), NativeScalar::I64(17)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::Bool(true)])
    );
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    let audit = artifact.audit(wrapper).unwrap();
    assert_eq!(audit.heap_dictionary_allocations, 1);
    assert_eq!(audit.heap_dictionary_publications, 1);
    assert_eq!(audit.dictionary_method_stores, 1);
    assert_eq!(audit.releases, 1);

    artifact.fail_next_allocation();
    assert_eq!(
        artifact
            .invoke(wrapper, &[NativeScalar::I64(1), NativeScalar::I64(1)])
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory)
    );
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
}

#[test]
fn stack_dictionary_releases_owned_method_environment_and_reuses_slot() {
    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let schema = DictionarySchemaId::from_u32(0);
    let empty_cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([]),
        });
    let owned_cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                method: 0,
                offset: module.selected_target.layout().pointer_size,
                representation: module.representations.builtins.managed_environment,
            }]),
        });
    let method_signature = module.functions[dynamic_caller]
        .instructions
        .values()
        .find_map(|instruction| match instruction.operation {
            Instruction::CallIndirect { signature, .. } => Some(signature),
            _ => None,
        })
        .unwrap();
    let provenance = SourceAnchor::default();
    let i64_representation = module.representations.builtins.machine_i64;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.managed_environment;
    let borrowed_environment_representation = module.representations.builtins.borrowed_environment;
    let dictionary_representation = managed_dictionary_representation(&module, schema);
    let definition = DefId::from_u32(52);
    let slot = StackDictionarySlot::from_u32(0);
    let mut wrapper = LirFunction::new_declared(
        definition,
        "stack_dictionary_failure_cleanup".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let owned_environment;
    let second_owned_environment;
    let raw_stack;
    let dictionary;
    let second_raw_stack;
    let second_dictionary;
    let second_method_environment;
    let static_dictionary;
    let static_method_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut wrapper);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let denominator = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        static_dictionary = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef {
                dictionary: Loom::lir::ids::StaticDictionaryId::from_u32(0),
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(static_dictionary, ValueOwnership::Static);
        builder.set_environment_origin(
            static_dictionary,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let static_method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: static_dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(static_method[1], ValueOwnership::Static);
        builder.set_environment_origin(
            static_method[1],
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        static_method_environment = static_method[1];

        let raw_heap = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: empty_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw_heap,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: raw_heap,
                method: 0,
                function: static_method[0],
                environment: static_method[1],
                ownership: DictionaryMethodEnvironmentOwnership::Immortal,
            },
            &[],
            &[],
            provenance.clone(),
        );
        owned_environment = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary { raw: raw_heap },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            owned_environment,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(owned_environment, Some(NativeEnvironmentOrigin::RcHeap));

        raw_stack = builder.append_instruction(
            entry,
            Instruction::BeginStackDictionary {
                slot,
                schema,
                cleanup: owned_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw_stack,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: raw_stack,
                method: 0,
                function: static_method[0],
                environment: owned_environment,
                ownership: DictionaryMethodEnvironmentOwnership::Owned,
            },
            &[],
            &[],
            provenance.clone(),
        );
        dictionary = builder.append_instruction(
            entry,
            Instruction::PublishStackDictionary {
                raw: raw_stack,
                slot,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            dictionary,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        let one = builder.append_instruction(
            entry,
            Instruction::IConst { value: 1 },
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        let result = builder.append_instruction(
            entry,
            Instruction::IDivChecked {
                lhs: one,
                rhs: denominator,
            },
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::DestroyStackDictionary {
                dictionary,
                cleanup: owned_cleanup,
            },
            &[],
            &[],
            provenance.clone(),
        );
        builder.append_instruction(
            entry,
            Instruction::EndStackDictionaryLifetime { slot },
            &[],
            &[],
            provenance.clone(),
        );

        let second_raw_heap = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: empty_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_raw_heap,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: second_raw_heap,
                method: 0,
                function: static_method[0],
                environment: static_method[1],
                ownership: DictionaryMethodEnvironmentOwnership::Immortal,
            },
            &[],
            &[],
            provenance.clone(),
        );
        second_owned_environment = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary {
                raw: second_raw_heap,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_owned_environment,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(
            second_owned_environment,
            Some(NativeEnvironmentOrigin::RcHeap),
        );
        second_raw_stack = builder.append_instruction(
            entry,
            Instruction::BeginStackDictionary {
                slot,
                schema,
                cleanup: owned_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_raw_stack,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: second_raw_stack,
                method: 0,
                function: static_method[0],
                environment: second_owned_environment,
                ownership: DictionaryMethodEnvironmentOwnership::Owned,
            },
            &[],
            &[],
            provenance.clone(),
        );
        second_dictionary = builder.append_instruction(
            entry,
            Instruction::PublishStackDictionary {
                raw: second_raw_stack,
                slot,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_dictionary,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::StackDictionary {
                    owner: definition,
                    slot,
                },
            },
        );
        let second_method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: second_dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            },
            &[function_representation, borrowed_environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(
            second_method[1],
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        second_method_environment = second_method[1];
        builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee: second_method[0],
                signature: method_signature,
                arguments: smallvec::smallvec![second_method[1], one, one],
            },
            &[module.representations.builtins.boolean],
            &[LirType::Bool],
            provenance.clone(),
        );
        builder.append_instruction(
            entry,
            Instruction::DestroyStackDictionary {
                dictionary: second_dictionary,
                cleanup: owned_cleanup,
            },
            &[],
            &[],
            provenance.clone(),
        );
        builder.append_instruction(
            entry,
            Instruction::EndStackDictionaryLifetime { slot },
            &[],
            &[],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    let immortal = wrapper.ownership_provenance.immortal_static();
    wrapper.values[static_dictionary].ownership_atom = Some(immortal).into();
    wrapper.values[static_method_environment].ownership_atom = Some(immortal).into();
    let first_raw_bundle = wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![raw_stack],
        dictionary_representation,
        None,
    );
    let first_raw_atom = wrapper.ownership_provenance.create_borrowed_atom(
        dictionary_representation,
        Loom::lir::provenance::BorrowRoot::StackDictionary {
            owner: definition,
            slot,
        },
        None,
        Loom::lir::provenance::BorrowOrigin::Projection {
            source: first_raw_bundle,
            component: 0,
        },
    );
    wrapper.values[raw_stack].ownership_atom = Some(first_raw_atom).into();
    wrapper.ownership_provenance.bundles[first_raw_bundle].ownership_atom =
        Some(first_raw_atom).into();
    wrapper.ownership_provenance.bundles[first_raw_bundle].field_atoms[0] =
        Some(first_raw_atom).into();
    let first_region = match wrapper.ownership_provenance.atoms[first_raw_atom].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("stack dictionary has unexpected atom origin: {origin:?}"),
    };
    let first_dictionary_atom = wrapper
        .ownership_provenance
        .create_borrowed_atom_for_region(dictionary_representation, first_region);
    wrapper.values[dictionary].ownership_atom = Some(first_dictionary_atom).into();

    let second_raw_bundle = wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![second_raw_stack],
        dictionary_representation,
        None,
    );
    let second_raw_atom = wrapper.ownership_provenance.create_borrowed_atom(
        dictionary_representation,
        Loom::lir::provenance::BorrowRoot::StackDictionary {
            owner: definition,
            slot,
        },
        None,
        Loom::lir::provenance::BorrowOrigin::Projection {
            source: second_raw_bundle,
            component: 0,
        },
    );
    wrapper.values[second_raw_stack].ownership_atom = Some(second_raw_atom).into();
    wrapper.ownership_provenance.bundles[second_raw_bundle].ownership_atom =
        Some(second_raw_atom).into();
    wrapper.ownership_provenance.bundles[second_raw_bundle].field_atoms[0] =
        Some(second_raw_atom).into();
    let second_region = match wrapper.ownership_provenance.atoms[second_raw_atom].origin {
        Loom::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("reused stack dictionary has unexpected atom origin: {origin:?}"),
    };
    let second_dictionary_atom = wrapper
        .ownership_provenance
        .create_borrowed_atom_for_region(dictionary_representation, second_region);
    wrapper.values[second_dictionary].ownership_atom = Some(second_dictionary_atom).into();
    let second_dictionary_bundle = wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![second_dictionary],
        dictionary_representation,
        Some(second_dictionary_atom),
    );
    let second_method_atom = wrapper
        .ownership_provenance
        .create_projection_borrowed_atom(
            borrowed_environment_representation,
            Loom::lir::provenance::BorrowRoot::StackDictionary {
                owner: definition,
                slot,
            },
            Some(second_region),
            second_dictionary_bundle,
            0,
        );
    wrapper.values[second_method_environment].ownership_atom = Some(second_method_atom).into();
    let atom = wrapper.ownership_provenance.create_owned_atom(
        dictionary_representation,
        Loom::lir::provenance::OwnershipAtomSource::CallResult,
    );
    wrapper.values[owned_environment].ownership_atom = Some(atom).into();
    wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![owned_environment],
        dictionary_representation,
        Some(atom),
    );
    let second_atom = wrapper.ownership_provenance.create_owned_atom(
        dictionary_representation,
        Loom::lir::provenance::OwnershipAtomSource::CallResult,
    );
    wrapper.values[second_owned_environment].ownership_atom = Some(second_atom).into();
    wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![second_owned_environment],
        dictionary_representation,
        Some(second_atom),
    );
    let wrapper = module.functions.push(wrapper);
    module.entry_point = Some(wrapper);
    Loom::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(wrapper, &[NativeScalar::I64(1)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(1)])
    );
    let successful_events = artifact.runtime_state().events.len();
    assert_eq!(artifact.runtime_state().live_objects, 0);
    assert_eq!(
        artifact.invoke(wrapper, &[NativeScalar::I64(0)]).unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    assert_eq!(
        state
            .events
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Release { .. }))
            .count(),
        3
    );
    assert!(state.events.len() > successful_events);
    let audit = artifact.audit(wrapper).unwrap();
    assert_eq!(audit.fixed_dictionary_slots, 1);
    assert_eq!(audit.stack_dictionary_begins, 2);
    assert_eq!(audit.stack_dictionary_destructions, 2);
    assert_eq!(audit.stack_dictionary_ends, 2);
    assert_eq!(audit.stack_dictionary_failure_cleanups, 1);
    assert_eq!(audit.dictionary_field_releases, 3);
}

#[test]
fn runtime_dictionary_method_cannot_escape_its_borrow_without_promotion() {
    let (mut module, wrapper, dynamic_caller) = runtime_equality_dictionary_module();
    let method_environment = module.functions[dynamic_caller]
        .instructions
        .values()
        .find_map(|instruction| {
            matches!(
                instruction.operation,
                Instruction::LoadDictionaryMethod { .. }
            )
            .then_some(instruction.results[1])
        })
        .unwrap();
    let borrowed_environment = module.representations.builtins.borrowed_environment;
    let escaped_result = AbiResult {
        ty: LirType::EnvironmentRef,
        representation: borrowed_environment,
        ownership: ResultOwnership::Produced,
    };
    module.functions[dynamic_caller].abi_signature.returns =
        smallvec::smallvec![escaped_result.clone()];
    let entry = module.functions[dynamic_caller].entry_block.unwrap();
    module.functions[dynamic_caller].blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Loom::lir::inst::Terminator::Return {
        values: smallvec::smallvec![method_environment],
    };
    module.functions[wrapper].abi_signature.returns = smallvec::smallvec![escaped_result];
    let wrapper_result = module.functions[wrapper]
        .instructions
        .values()
        .find_map(|instruction| {
            matches!(instruction.operation, Instruction::CallStatic { .. })
                .then_some(instruction.results[0])
        })
        .unwrap();
    module.functions[wrapper].values[wrapper_result].lir_type = LirType::EnvironmentRef;
    module.functions[wrapper].values[wrapper_result].representation = borrowed_environment;
    let error = OwnershipValidatedLirModule::validate(module)
        .err()
        .expect("a borrowed method environment cannot become a produced result");
    assert!(
        format!("{error:#}").contains("incompatible representation"),
        "{error:#}"
    );
}

#[test]
fn promoted_method_and_shared_environment_survive_two_heap_dictionaries() {
    let (mut module, _, dynamic_caller) = runtime_equality_dictionary_module();
    let schema = DictionarySchemaId::from_u32(0);
    let empty_cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([]),
        });
    let owned_cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: Box::new([DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                method: 0,
                offset: module.selected_target.layout().pointer_size,
                representation: module.representations.builtins.managed_environment,
            }]),
        });
    let method_signature = module.functions[dynamic_caller]
        .instructions
        .values()
        .find_map(|instruction| match instruction.operation {
            Instruction::CallIndirect { signature, .. } => Some(signature),
            _ => None,
        })
        .unwrap();
    let provenance = SourceAnchor::default();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.managed_environment;
    let borrowed_environment_representation = module.representations.builtins.borrowed_environment;
    let dictionary_representation = managed_dictionary_representation(&module, schema);
    let definition = DefId::from_u32(53);
    let mut wrapper = LirFunction::new_declared(
        definition,
        "promote_projected_dictionary_method".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::Bool,
                representation: bool_representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let inner;
    let outer;
    let promoted;
    let promoted_borrow;
    let shared_alias;
    let second_outer;
    let static_dictionary;
    let static_method_environment;
    let method_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut wrapper);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        static_dictionary = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef {
                dictionary: Loom::lir::ids::StaticDictionaryId::from_u32(0),
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(static_dictionary, ValueOwnership::Static);
        builder.set_environment_origin(
            static_dictionary,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let static_method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: static_dictionary,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(static_method[1], ValueOwnership::Static);
        builder.set_environment_origin(
            static_method[1],
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        static_method_environment = static_method[1];
        let raw_inner = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: empty_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw_inner,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: raw_inner,
                method: 0,
                function: static_method[0],
                environment: static_method[1],
                ownership: DictionaryMethodEnvironmentOwnership::Immortal,
            },
            &[],
            &[],
            provenance.clone(),
        );
        inner = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary { raw: raw_inner },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            inner,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(inner, Some(NativeEnvironmentOrigin::RcHeap));
        let raw_outer = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: owned_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            raw_outer,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: raw_outer,
                method: 0,
                function: static_method[0],
                environment: inner,
                ownership: DictionaryMethodEnvironmentOwnership::Owned,
            },
            &[],
            &[],
            provenance.clone(),
        );
        outer = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary { raw: raw_outer },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            outer,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(outer, Some(NativeEnvironmentOrigin::RcHeap));
        let method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: outer,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(
            method[1],
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        method_environment = method[1];
        promoted = builder.append_instruction(
            entry,
            Instruction::Retain { value: method[1] },
            &[environment_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            promoted,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::Retain,
            },
        );
        builder.set_environment_origin(promoted, Some(NativeEnvironmentOrigin::RcHeap));
        promoted_borrow = builder.append_instruction(
            entry,
            Instruction::BorrowProjection { value: promoted },
            &[borrowed_environment_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            promoted_borrow,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.set_environment_origin(promoted_borrow, Some(NativeEnvironmentOrigin::RcHeap));
        shared_alias = builder.append_instruction(
            entry,
            Instruction::Retain { value: method[1] },
            &[environment_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            shared_alias,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::Retain,
            },
        );
        builder.set_environment_origin(shared_alias, Some(NativeEnvironmentOrigin::RcHeap));
        let second_raw_outer = builder.append_instruction(
            entry,
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: owned_cleanup,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_raw_outer,
            ValueOwnership::Borrowed {
                source: Loom::lir::types::BorrowSource::Projection,
            },
        );
        builder.append_instruction(
            entry,
            Instruction::StoreDictionaryMethod {
                raw: second_raw_outer,
                method: 0,
                function: method[0],
                environment: shared_alias,
                ownership: DictionaryMethodEnvironmentOwnership::Owned,
            },
            &[],
            &[],
            provenance.clone(),
        );
        second_outer = builder.append_instruction(
            entry,
            Instruction::PublishHeapDictionary {
                raw: second_raw_outer,
            },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(
            second_outer,
            ValueOwnership::Owned {
                origin: Loom::lir::function::OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(second_outer, Some(NativeEnvironmentOrigin::RcHeap));
        builder.append_instruction(
            entry,
            Instruction::Release { value: outer },
            &[],
            &[],
            provenance.clone(),
        );
        builder.append_instruction(
            entry,
            Instruction::Release {
                value: second_outer,
            },
            &[],
            &[],
            provenance.clone(),
        );
        let result = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee: method[0],
                signature: method_signature,
                arguments: smallvec::smallvec![promoted_borrow, left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::Release { value: promoted },
            &[],
            &[],
            provenance.clone(),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    let immortal = wrapper.ownership_provenance.immortal_static();
    wrapper.values[static_dictionary].ownership_atom = Some(immortal).into();
    wrapper.values[static_method_environment].ownership_atom = Some(immortal).into();
    let outer_atom = wrapper.ownership_provenance.create_owned_atom(
        dictionary_representation,
        Loom::lir::provenance::OwnershipAtomSource::CallResult,
    );
    wrapper.values[outer].ownership_atom = Some(outer_atom).into();
    let outer_bundle = wrapper.ownership_provenance.record_bundle(
        smallvec::smallvec![outer],
        dictionary_representation,
        Some(outer_atom),
    );
    let method_atom = wrapper
        .ownership_provenance
        .create_projection_borrowed_atom(
            environment_representation,
            Loom::lir::provenance::BorrowRoot::OwnedAtom(outer_atom),
            None,
            outer_bundle,
            0,
        );
    wrapper.values[method_environment].ownership_atom = Some(method_atom).into();
    for (value, representation, source) in [
        (
            inner,
            dictionary_representation,
            Loom::lir::provenance::OwnershipAtomSource::CallResult,
        ),
        (
            promoted,
            environment_representation,
            Loom::lir::provenance::OwnershipAtomSource::Retain,
        ),
        (
            shared_alias,
            environment_representation,
            Loom::lir::provenance::OwnershipAtomSource::Retain,
        ),
        (
            second_outer,
            dictionary_representation,
            Loom::lir::provenance::OwnershipAtomSource::CallResult,
        ),
    ] {
        let atom = wrapper
            .ownership_provenance
            .create_owned_atom(representation, source);
        wrapper.values[value].ownership_atom = Some(atom).into();
        wrapper.ownership_provenance.record_bundle(
            smallvec::smallvec![value],
            representation,
            Some(atom),
        );
    }
    let promoted_atom = wrapper.values[promoted]
        .ownership_atom
        .expand()
        .expect("promoted method must own its environment");
    let projection_atom = wrapper
        .ownership_provenance
        .create_projection_borrowed_atom(
            borrowed_environment_representation,
            Loom::lir::provenance::BorrowRoot::OwnedAtom(promoted_atom),
            None,
            Loom::lir::ids::ValueBundleId::from_u32(0),
            0,
        );
    wrapper.values[promoted_borrow].ownership_atom = Some(projection_atom).into();
    let wrapper = module.functions.push(wrapper);
    module.entry_point = Some(wrapper);
    Loom::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact
            .invoke(wrapper, &[NativeScalar::I64(21), NativeScalar::I64(21)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::Bool(true)])
    );
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_eq!(state.live_roots, 0);
    let released_children = state
        .events
        .iter()
        .filter_map(|event| match event {
            NormalizedOwnershipEvent::ReleaseField { child, .. } => Some(*child),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(released_children.len(), 2);
    assert_eq!(released_children[0], released_children[1]);
    let audit = artifact.audit(wrapper).unwrap();
    assert_eq!(audit.retains, 2);
    assert_eq!(audit.releases, 3);
    assert_eq!(audit.indirect_calls, 1);
}

#[test]
fn native_preflight_rejects_an_unproved_readonly_dictionary_load() {
    let (module, _, _) = runtime_equality_dictionary_module();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let load = legal
        .functions
        .values_mut()
        .flat_map(|function| function.instructions.values_mut())
        .find_map(|instruction| match &mut instruction.operation {
            BackendInstruction::LoadDictionaryMethod { load_policy, .. } => Some(load_policy),
            _ => None,
        })
        .unwrap();
    load.trusted = false;
    load.readonly = true;
    assert!(native_jit::compile(legal).is_err());
}

fn runtime_monoid_choice_module() -> (LirModule, Loom::lir::ids::LirFunctionId) {
    use Loom::pcg::callable_signature::{CallableEntrySignature, SemanticObject};

    let mut module = LirModule::new();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.static_environment;
    let provenance = SourceAnchor::default();
    let method_abi = AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: environment_representation,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::I64,
            representation: i64_representation,
            ownership: ResultOwnership::Trivial,
        }],
    };
    let method_abi_id = module.abi_signatures.push(method_abi.clone());
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            i64_object, i64_object
        ]));
    let signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module
        .callable_signatures
        .resolve(signature, method_abi_id)
        .unwrap();
    let mut representation_builder = module.representations.to_builder();
    let callable_representation = representation_builder
        .push_callable(signature, module.selected_target.layout())
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();

    let make_thunk = |module: &mut LirModule,
                      name: &str,
                      operation: PrimitiveId,
                      definition: u32|
     -> Loom::lir::ids::LirFunctionId {
        let mut function = LirFunction::new_declared(
            DefId::from_u32(definition),
            name.into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            method_abi.clone(),
            provenance.clone(),
        );
        function.mark_closure_helper(DefId::from_u32(definition));
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let environment = builder.append_block_parameter(
            entry,
            environment_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        builder.set_environment_origin(environment, Some(NativeEnvironmentOrigin::ImmortalStatic));
        let lhs = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let rhs = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let operation = match operation {
            PrimitiveId::I64AddWrapping => Instruction::IAddWrapping { lhs, rhs },
            PrimitiveId::I64MulWrapping => Instruction::IMulWrapping { lhs, rhs },
            _ => unreachable!(),
        };
        let result = builder.append_instruction(
            entry,
            operation,
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance.clone(),
            )
            .unwrap();
        module.functions.push(function)
    };
    let add = make_thunk(
        &mut module,
        "__dict_thunk_add",
        PrimitiveId::I64AddWrapping,
        10,
    );
    let multiply = make_thunk(
        &mut module,
        "__dict_thunk_multiply",
        PrimitiveId::I64MulWrapping,
        11,
    );

    let schema = DictionarySchemaId::from_u32(0);
    assert_eq!(
        module.dictionary_layouts.push(DictionaryLayout {
            schema,
            methods: Box::new([DictionaryMethodMapping {
                theory_operation: 0,
                logical_ordinal: 0,
                unit_ordinal: 0,
                callable_representation,
                unit_offset: 0,
                function_offset: 0,
                environment_offset: module.selected_target.layout().pointer_size,
            }]),
            values: Box::new([]),
            size: module.selected_target.layout().pointer_size * 2,
            alignment: module.selected_target.layout().pointer_alignment,
            target: module.selected_target.compact_fingerprint(),
        }),
        schema
    );
    let mut representation_builder = module.representations.to_builder();
    let dictionary_representation = representation_builder
        .push_dictionary(
            schema,
            Loom::lir::module::OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();
    let mut push_dictionary = |function| {
        module
            .static_dictionaries
            .entries
            .push(MaterializedStaticDictionary {
                layout: schema,
                methods: Box::new([MaterializedStaticDictionaryMethod {
                    theory_operation: 0,
                    function,
                    function_offset: 0,
                    environment_offset: module.selected_target.layout().pointer_size,
                }]),
                values_i64: Box::new([]),
                size: module.selected_target.layout().pointer_size * 2,
                alignment: module.selected_target.layout().pointer_alignment,
            })
    };
    let additive = push_dictionary(add);
    let multiplicative = push_dictionary(multiply);

    let mut caller = LirFunction::new_declared(
        DefId::from_u32(12),
        "dynamic_monoid_fold".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(2),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::Bool,
                representation: bool_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_representation,
                ownership: ResultOwnership::Trivial,
            }],
        },
        provenance.clone(),
    );
    let dictionary_parameter;
    let method_environment;
    let mut static_dictionary_values = Vec::new();
    {
        let mut builder = LirFunctionBuilder::new(&mut caller);
        let entry = builder.create_block();
        let add_block = builder.create_block();
        let multiply_block = builder.create_block();
        let join = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let select_multiply = builder.append_block_parameter(
            entry,
            bool_representation,
            LirType::Bool,
            provenance.clone(),
        );
        dictionary_parameter = builder.append_block_parameter(
            join,
            dictionary_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder.set_value_ownership(dictionary_parameter, ValueOwnership::Static);
        builder.set_environment_origin(
            dictionary_parameter,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        builder
            .terminate(
                entry,
                Loom::lir::inst::Terminator::Branch {
                    condition: select_multiply,
                    then_target: multiply_block,
                    then_args: smallvec::smallvec![],
                    else_target: add_block,
                    else_args: smallvec::smallvec![],
                },
                provenance.clone(),
            )
            .unwrap();
        for (block, dictionary) in [(add_block, additive), (multiply_block, multiplicative)] {
            let value = builder.append_instruction(
                block,
                Instruction::StaticDictionaryRef { dictionary },
                &[dictionary_representation],
                &[LirType::EnvironmentRef],
                provenance.clone(),
            )[0];
            builder.set_value_ownership(value, ValueOwnership::Static);
            builder.set_environment_origin(value, Some(NativeEnvironmentOrigin::ImmortalStatic));
            static_dictionary_values.push(value);
            builder
                .terminate(
                    block,
                    Loom::lir::inst::Terminator::Jump {
                        target: join,
                        args: smallvec::smallvec![value],
                    },
                    provenance.clone(),
                )
                .unwrap();
        }
        let method = builder.append_instruction(
            join,
            Instruction::LoadDictionaryMethod {
                dictionary: dictionary_parameter,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(method[1], ValueOwnership::Static);
        builder.set_environment_origin(method[1], Some(NativeEnvironmentOrigin::ImmortalStatic));
        method_environment = method[1];
        let constants = [2, 3, 4].map(|value| {
            builder.append_instruction(
                join,
                Instruction::IConst { value },
                &[i64_representation],
                &[LirType::I64],
                provenance.clone(),
            )[0]
        });
        let first = builder.append_instruction(
            join,
            Instruction::CallIndirect {
                callee: method[0],
                signature: method_abi_id,
                arguments: smallvec::smallvec![method[1], constants[0], constants[1]],
            },
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        let result = builder.append_instruction(
            join,
            Instruction::CallIndirect {
                callee: method[0],
                signature: method_abi_id,
                arguments: smallvec::smallvec![method[1], first, constants[2]],
            },
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                join,
                Loom::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    let immortal = caller.ownership_provenance.immortal_static();
    caller.values[dictionary_parameter].ownership_atom = Some(immortal).into();
    caller.values[method_environment].ownership_atom = Some(immortal).into();
    for value in static_dictionary_values {
        caller.values[value].ownership_atom = Some(immortal).into();
    }
    let caller = module.functions.push(caller);
    module.entry_point = Some(caller);
    (module, caller)
}

#[test]
fn runtime_dictionary_choice_preserves_additive_and_multiplicative_model_identity() {
    let (module, caller) = runtime_monoid_choice_module();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(0)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(9)]
    );
    assert_eq!(
        interpreter
            .call(caller, &[RuntimeValue::I64(1)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(24)]
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    for (selection, expected) in [(false, 9), (true, 24)] {
        assert_eq!(
            artifact
                .invoke(caller, &[NativeScalar::Bool(selection)])
                .unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)])
        );
    }
    let audit = artifact.audit(caller).unwrap();
    assert_eq!(audit.static_dictionary_references, 2);
    assert_eq!(audit.dictionary_bundle_projections, 1);
    assert_eq!(audit.dictionary_component_loads, 2);
    assert_eq!(audit.indirect_calls, 2);
    assert_eq!(audit.heap_allocations, 0);
    assert_eq!(audit.retains, 0);
    assert_eq!(audit.releases, 0);
}

#[cfg(test)]
#[path = "ei80_native_jit_tests.rs"]
mod ei80;
