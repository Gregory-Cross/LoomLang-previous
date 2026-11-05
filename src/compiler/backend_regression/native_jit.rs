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
    if let Some(source) = &module.private_p0_s1 {
        let initializer = *source.roots().first().expect("private fixture initializer");
        let mut interpreter = Interpreter::validate(module).unwrap();
        let mut profile = Loom::lir::types::P0S1Profile::single(0).unwrap();
        profile.setup_request_bytes = interpreter
            .p0_s1_setup_request(initializer, profile.root_records)
            .unwrap();
        let initialized = interpreter
            .initialize_p0_s1_root(initializer, profile)
            .unwrap();
        let [
            RuntimeValue::Function(entry),
            RuntimeValue::Environment(environment),
        ] = initialized.as_slice()
        else {
            panic!("private fixture initializer did not return a callable pair")
        };
        return (*entry, *environment);
    }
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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            if case == "iterate_countdown" {
                cp001_actual_environment(
                    native.jit_artifact(),
                    cp001_source_initializer(&discovery),
                )
                .invoke(&arguments)
                .unwrap()
            } else {
                native.jit_artifact().invoke(entry, &arguments).unwrap()
            },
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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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
    lower_borrowed_callable_joins_with_protocol_controls(false)
}

fn lower_borrowed_callable_joins_with_protocol_controls(
    include_contract_controls: bool,
) -> (
    Loom::lir::LirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::LirFunctionId,
) {
    let mut structures = StructureGraph::new();
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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

    if include_contract_controls {
        // Both selector branches carry the original adder protocol. Bind that
        // source fact before adding a second i64 -> i64 protocol: scalar width
        // alone cannot disambiguate the selectors' indirect calls.
        for selected_value in [selected, same_selected] {
            module.node_semantic_signatures[selected_value] =
                Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
                    source: selector_domain,
                    target: adder_object,
                });
        }
        // These protocols differ in semantic ownership convention while scalar
        // lowering gives them exactly the same logical and physical entry ABI.
        let consumed_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        assert_ne!(
            module
                .callable_signatures
                .semantic(adder_signature)
                .unwrap(),
            module
                .callable_signatures
                .semantic(consumed_signature)
                .unwrap(),
        );
        let consumed_helper = module.definitions.push(MonoCatDefinition {
            name: "borrowed_join.consumed_adder".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: helper_root,
            signature: Some(ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        module.callable_signatures.by_definition[consumed_helper] = Some(consumed_signature);
        module.callable_signatures.outputs_by_definition[consumed_helper] = Some(i64_object);
        let consumed_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(consumed_signature));
        let consumed_factory_root = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: consumed_helper,
                captures: smallvec::smallvec![BoundId::from_u32(0)],
            },
            SourceAnchor::default(),
        );
        let consumed_factory = module.definitions.push(MonoCatDefinition {
            name: "borrowed_join.make_consumed_adder".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: consumed_factory_root,
            signature: Some(ConcreteMorphismSignature {
                source: i64_structure,
                target: closure_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let factory_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: consumed_object,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[consumed_factory] = Some(factory_signature);
        module.callable_signatures.outputs_by_definition[consumed_factory] = Some(consumed_object);

        let callable = module
            .graph
            .add_node(MonoCatNode::CatFst, SourceAnchor::default());
        let argument = module
            .graph
            .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        let consumer_root = module.graph.add_node(
            MonoCatNode::CatEval {
                closure: callable,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::default(),
        );
        let consumer = module.definitions.push(MonoCatDefinition {
            name: "borrowed_join.consume_adder".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root: consumer_root,
            signature: Some(ConcreteMorphismSignature {
                source: closure_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let consumer_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                adder_object,
                i64_object
            ]));
        // The consumer's first user parameter is the original adder object.
        // Supply its protocol directly instead of inferring it from i64 width.
        module.node_semantic_signatures[callable] =
            Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
                source: consumer_domain,
                target: adder_object,
            });
        // SOURCE: the argument is the second field of this exact consumer domain.
        module.node_semantic_signatures[argument] =
            Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
                source: consumer_domain,
                target: i64_object,
            });
        let consumer_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: consumer_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[consumer] = Some(consumer_signature);
        module.callable_signatures.outputs_by_definition[consumer] = Some(i64_object);
    }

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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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

fn cp001_actual_environment(
    artifact: &native_jit::JitArtifact,
    initializer: Loom::lir::ids::LirFunctionId,
) -> native_jit::NativeClosureHandle {
    match artifact.create_closure(initializer, &[]).unwrap() {
        NativeClosureOutcome::Returned(handle) => handle,
        NativeClosureOutcome::Trapped(trap) => panic!("fixture initializer trapped: {trap:?}"),
    }
}

fn cp001_source_initializer(module: &LirModule) -> Loom::lir::ids::LirFunctionId {
    module
        .functions
        .iter()
        .find_map(|(id, function)| {
            (matches!(function.origin, FunctionOrigin::Source(_))
                && function.abi_signature.params.is_empty())
            .then_some(id)
        })
        .expect("fixture initializer")
}

fn differential(
    case: &str,
    cases: &[Vec<i64>],
    expected: &[i64],
) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
    let module = lower(case);
    let initializer = cp001_source_initializer(&module);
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
    let actual_environment = matches!(case, "iterate_countdown" | "recursive_factorial")
        .then(|| cp001_actual_environment(&artifact, initializer));
    for (arguments, expected) in cases.iter().zip(interpreted) {
        let arguments = arguments
            .iter()
            .copied()
            .map(NativeScalar::I64)
            .collect::<Vec<_>>();
        assert_eq!(
            match actual_environment.as_ref() {
                Some(handle) => handle.invoke(&arguments).unwrap(),
                None => artifact.invoke(entry, &arguments).unwrap(),
            },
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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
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
    let initializer = cp001_source_initializer(&module);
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
    let before = artifact.runtime_state();
    let error = artifact
        .invoke_into(entry, &[NativeScalar::I64(12)], &mut output)
        .unwrap_err();
    assert!(
        matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message.contains("no host export wrapper"))
    );
    assert_eq!(output, [sentinel]);
    assert_eq!(artifact.runtime_state(), before);
    let handle = cp001_actual_environment(&artifact, initializer);
    assert_eq!(
        handle.invoke(&[NativeScalar::I64(12)]).unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    );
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
            sum_groups: Vec::new(),
            custody_profile: None,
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

fn native_retain_preflight_fixture() -> (
    Loom::lir::backend_legal::BackendLegalLirModule,
    Loom::lir::ids::LirFunctionId,
    Loom::lir::ids::BackendInstId,
) {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    legal.validate_for_target(&target).unwrap();
    assert!(
        legal
            .functions
            .values()
            .all(
                |function| function.instructions.values().all(|instruction| !matches!(
                    instruction.operation,
                    BackendInstruction::P0S1 { .. } | BackendInstruction::P0S2 { .. }
                ))
            ),
        "the Retain witness must use the ordinary no-S2 native preflight route"
    );
    let (function_id, instruction_id) = legal
        .functions
        .iter()
        .find_map(|(function_id, function)| {
            function.blocks.values().find_map(|block| {
                block.instructions.iter().find_map(|&instruction_id| {
                    matches!(
                        function.instructions[instruction_id].operation,
                        BackendInstruction::Retain { .. }
                    )
                    .then_some((function_id, instruction_id))
                })
            })
        })
        .expect("the ordinary fixture must contain a scheduled Retain");
    (legal, function_id, instruction_id)
}

#[test]
fn native_preflight_rejects_a_missing_retain_operand_without_unwinding() {
    let (mut legal, function_id, instruction_id) = native_retain_preflight_fixture();
    let missing = Loom::lir::ids::BackendValueId::from_u32(
        u32::try_from(legal.functions[function_id].values.len()).unwrap(),
    );
    assert!(legal.functions[function_id].values.get(missing).is_none());
    let BackendInstruction::Retain { value } =
        &mut legal.functions[function_id].instructions[instruction_id].operation
    else {
        unreachable!()
    };
    *value = missing;

    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| native_jit::compile(legal)));
    let error = match result {
        Ok(Err(error)) => error,
        Ok(Ok(_)) => panic!("an absent Retain operand must not compile"),
        Err(_) => panic!("an absent Retain operand must not unwind from native preflight"),
    };
    let expected = format!(
        "function {} instruction {} references value {}",
        function_id.as_u32(),
        instruction_id.as_u32(),
        missing.as_u32()
    );
    assert!(
        matches!(error, native_jit::NativeJitError::MissingValue(ref detail) if detail == &expected),
        "unexpected Retain operand diagnostic: {error}"
    );
}

#[test]
fn native_preflight_accepts_a_valid_ordinary_retain() {
    let (legal, _, _) = native_retain_preflight_fixture();
    native_jit::compile(legal).expect("the valid ordinary Retain fixture must compile");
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
fn jit_host_callable_contract_rejects_selector_before_native_entry() {
    let (module, factory, _, selector_factory, _, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let adder = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("adder factory trapped: {trap:?}"),
    };
    let selector = match artifact
        .create_closure_with_arguments(selector_factory, &[NativeArgument::Closure(&adder)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("selector factory trapped: {trap:?}"),
    };

    // The factory expects I64 -> I64; selector instead has (I64, I64) -> I64.
    // Only submit it to the factory. Never invoke a mismatched returned closure.
    let before = artifact.runtime_state();
    assert!(matches!(
        artifact.create_closure_with_arguments(
            selector_factory,
            &[NativeArgument::Closure(&selector)],
        ),
        Err(native_jit::NativeJitError::InvalidInvocation(ref detail))
            if detail.contains("callable contract mismatch")
    ));
    assert_eq!(artifact.runtime_state(), before);
    assert_eq!(
        selector
            .invoke(&[NativeScalar::I64(0), NativeScalar::I64(3)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert_eq!(
        adder.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(selector);
    drop(adder);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_host_callable_contract_match_preserves_borrowed_root() {
    let (module, factory, _, selector_factory, _, _, _) = lower_borrowed_callable_joins();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let adder = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("adder factory trapped: {trap:?}"),
    };
    let selector = match artifact
        .create_closure_with_arguments(selector_factory, &[NativeArgument::Closure(&adder)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("matching factory trapped: {trap:?}"),
    };
    drop(selector);
    assert_eq!(
        adder.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(adder);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_host_callable_contract_rejects_cross_artifact_identity_collision() {
    let compile_fixture = || {
        let (module, factory, _, selector_factory, _, _, _) = lower_borrowed_callable_joins();
        let target = module.selected_target.clone();
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        (
            native_jit::compile(legal).unwrap(),
            factory,
            selector_factory,
        )
    };
    let (artifact, _, selector_factory) = compile_fixture();
    let (other_artifact, factory, _) = compile_fixture();
    let foreign_adder = match other_artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("foreign factory trapped: {trap:?}"),
    };
    let before = artifact.runtime_state();
    let other_before = other_artifact.runtime_state();
    assert!(matches!(
        artifact.create_closure_with_arguments(
            selector_factory,
            &[NativeArgument::Closure(&foreign_adder)],
        ),
        Err(native_jit::NativeJitError::InvalidInvocation(ref detail))
            if detail.contains("different JIT artifact")
    ));
    assert_eq!(artifact.runtime_state(), before);
    assert_eq!(other_artifact.runtime_state(), other_before);
    assert_eq!(
        foreign_adder.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(foreign_adder);
    assert_eq!(other_artifact.runtime_state().live_roots, 0);
    assert_eq!(other_artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_host_callable_contract_rejects_consumed_wrapper_result_protocol() {
    let module = lower("wrap_consume");
    let factory = module
        .functions
        .iter()
        .find(|(_, function)| function.name == "make_adder")
        .map(|(function, _)| function)
        .unwrap();
    let consumer = module
        .functions
        .iter()
        .find(|(_, function)| function.name == "wrap_consume")
        .map(|(function, _)| function)
        .unwrap();
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let factory = match artifact.create_closure(factory, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("factory initializer trapped: {trap:?}"),
    };
    let consumer = match artifact.create_closure(consumer, &[]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("consumer initializer trapped: {trap:?}"),
    };

    // Both take one I64, but factory returns a callable and an adder returns I64.
    // This is a consumed argument through a callable invocation wrapper.
    let before = artifact.runtime_state();
    assert!(matches!(
        consumer.invoke_closure_with_arguments(&[NativeArgument::ConsumedClosure(&factory)]),
        Err(native_jit::NativeJitError::InvalidInvocation(ref detail))
            if detail.contains("callable contract mismatch")
    ));
    assert_eq!(artifact.runtime_state(), before);

    let adder = match factory.invoke_closure(&[NativeScalar::I64(5)]).unwrap() {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("adder factory trapped: {trap:?}"),
    };
    let wrapped = match consumer
        .invoke_closure_with_arguments(&[NativeArgument::ConsumedClosure(&adder)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("matching consumer trapped: {trap:?}"),
    };
    assert!(adder.invoke(&[NativeScalar::I64(3)]).is_err());
    assert_eq!(
        wrapped.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(wrapped);
    drop(adder);
    drop(consumer);
    drop(factory);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_host_callable_contract_rejects_parameter_protocol_retag_before_emission() {
    let module = lower("wrap_consume");
    let factory = module
        .functions
        .iter()
        .find(|(_, f)| f.name == "make_adder")
        .unwrap()
        .0;
    let factory_protocol = module.representations.entries
        [module.functions[factory].abi_signature.returns[0].representation]
        .kind
        .callable_signature()
        .unwrap();
    let (consumer, representation) = module
        .functions
        .iter()
        .find_map(|(id, f)| {
            if !matches!(f.origin, FunctionOrigin::ClosureHelper { .. }) {
                return None;
            }
            f.abi_signature
                .params
                .iter()
                .find(|p| {
                    p.role == Loom::lir::types::AbiParameterRole::User
                        && p.ownership == Loom::lir::types::ParameterOwnership::Consumed
                        && module.representations.entries[p.representation]
                            .kind
                            .callable_signature()
                            .is_some()
                })
                .map(|p| (id, p.representation))
        })
        .unwrap();
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_ne!(
        legal.representations[representation]
            .kind
            .callable_signature(),
        Some(factory_protocol)
    );
    let original = legal.representations[representation].clone();
    let abi = legal.functions[consumer].abi_signature.clone();
    let physical = legal.functions[consumer].physical_abi.clone();
    // Change only the semantic tag. Never instantiate or invoke a mismatched result.
    legal.representations[representation].kind =
        Loom::lir::module::RepresentationKind::callable(factory_protocol).unwrap();
    assert_eq!(
        legal.representations[representation].components,
        original.components
    );
    assert_eq!(
        legal.representations[representation].ownership,
        original.ownership
    );
    assert_eq!(
        legal.representations[representation].passing,
        original.passing
    );
    assert_eq!(legal.functions[consumer].abi_signature, abi);
    assert_eq!(legal.functions[consumer].physical_abi, physical);
    assert!(matches!(native_jit::compile(legal),
        Err(native_jit::NativeJitError::UnsupportedValueShape(ref detail))
            if detail.contains("native callable representation differs from trusted storage result")
    ));
}

#[test]
fn jit_host_callable_contract_rejects_entry_origin_rebinding() {
    let (module, _, _, _, _, _, _) = lower_borrowed_callable_joins();
    let adder = module
        .functions
        .iter()
        .find(|(_, f)| f.name == "borrowed_join.adder")
        .unwrap()
        .0;
    let selector = module
        .functions
        .iter()
        .find(|(_, f)| f.name == "borrowed_join.selector")
        .unwrap()
        .0;
    let target = module.selected_target.clone();
    let mut legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_ne!(
        legal.functions[adder].origin,
        legal.functions[selector].origin
    );
    legal.functions[adder].origin = legal.functions[selector].origin;
    assert!(native_jit::compile(legal).is_err());
}

#[test]
fn jit_host_callable_contract_rejects_same_width_owned_consumed_protocol() {
    let (module, factory, _, _, _, _, _) =
        lower_borrowed_callable_joins_with_protocol_controls(true);
    let find = |name: &str| {
        module
            .functions
            .iter()
            .find(|(_, f)| f.name == name)
            .unwrap()
            .0
    };
    let good_entry = find("borrowed_join.adder");
    let wrong_entry = find("borrowed_join.consumed_adder");
    let wrong_factory = find("borrowed_join.make_consumed_adder");
    let consumer = find("borrowed_join.consume_adder");
    for entry in [good_entry, wrong_entry] {
        assert!(matches!(
            module.functions[entry].origin,
            FunctionOrigin::ClosureHelper { .. }
        ));
    }
    let good_protocol = module.callable_signatures.by_definition
        [module.functions[good_entry].source_def_id().unwrap()]
    .unwrap();
    let wrong_protocol = module.callable_signatures.by_definition
        [module.functions[wrong_entry].source_def_id().unwrap()]
    .unwrap();
    assert_ne!(
        module.callable_signatures.semantic(good_protocol).unwrap(),
        module.callable_signatures.semantic(wrong_protocol).unwrap()
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_eq!(
        legal.functions[good_entry].abi_signature,
        legal.functions[wrong_entry].abi_signature
    );
    assert_eq!(
        legal.functions[good_entry].physical_abi,
        legal.functions[wrong_entry].physical_abi
    );
    let artifact = native_jit::compile(legal).unwrap();
    let wrong = match artifact
        .create_closure(wrong_factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("wrong-protocol factory trapped: {trap:?}"),
    };
    assert_eq!(wrong.disposition(), NativeRootDisposition::OwnedRcHeap);
    let before = artifact.runtime_state();
    assert!(matches!(artifact.invoke_with_arguments(consumer, &[
        NativeArgument::ConsumedClosure(&wrong), NativeArgument::Scalar(NativeScalar::I64(3)),
    ]), Err(native_jit::NativeJitError::InvalidInvocation(ref detail))
        if detail.contains("callable contract mismatch")));
    assert_eq!(artifact.runtime_state(), before);
    assert_eq!(
        wrong.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(wrong);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);

    // A generated helper with the declared protocol still transfers its owned root.
    let good = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("matching factory trapped: {trap:?}"),
    };
    assert_eq!(good.disposition(), NativeRootDisposition::OwnedRcHeap);
    assert_eq!(
        artifact
            .invoke_with_arguments(
                consumer,
                &[
                    NativeArgument::ConsumedClosure(&good),
                    NativeArgument::Scalar(NativeScalar::I64(3)),
                ]
            )
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert!(good.invoke(&[NativeScalar::I64(3)]).is_err());
    drop(good);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn jit_host_callable_contract_generated_helper_remains_callable() {
    let (module, factory, _, selector_factory, _, _, _) = lower_borrowed_callable_joins();
    let entry = module
        .functions
        .iter()
        .find(|(_, f)| f.name == "borrowed_join.adder")
        .unwrap()
        .0;
    assert!(matches!(
        module.functions[entry].origin,
        FunctionOrigin::ClosureHelper { .. }
    ));
    let definition = module.functions[entry].source_def_id().unwrap();
    assert!(module.callable_signatures.by_definition[definition].is_some());
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let adder = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("generated helper factory trapped: {trap:?}"),
    };
    let selector = match artifact
        .create_closure_with_arguments(selector_factory, &[NativeArgument::Closure(&adder)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("generated consumer trapped: {trap:?}"),
    };
    assert_eq!(
        selector
            .invoke(&[NativeScalar::I64(0), NativeScalar::I64(3)])
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(selector);
    drop(adder);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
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

    assert!(matches!(
        native_jit::compile(legal),
        Err(native_jit::NativeJitError::UnsupportedValueShape(ref detail))
            if detail == "native callable helper environment differs from trusted storage result"
    ));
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
    assert!(matches!(
        native_jit::compile(legal),
        Err(native_jit::NativeJitError::UnsupportedValueShape(ref detail))
            if detail == "native callable helper environment differs from trusted storage result"
    ));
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
        sum_groups: Vec::new(),
        custody_profile: None,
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
        sum_groups: Vec::new(),
        custody_profile: None,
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
            sum_groups: caller_abi.sum_groups.clone(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
        sum_groups: Vec::new(),
        custody_profile: None,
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
            sum_groups: Vec::new(),
            custody_profile: None,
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

// These owning controls parse real Loom source. They use only the existing test
// backend route; they confer no EffectAudited/UsageLinearity or target authority.
struct P0S1SourceFile(std::path::PathBuf);
impl P0S1SourceFile {
    fn new(source: &str) -> Self {
        use std::io::Write;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom-p0-s1-{}-{time}-{nonce}.loom",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}
impl Drop for P0S1SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

const P0_S1_LENGTH_SOURCE: &str =
    "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
const P0_S1_PAIR_SOURCE: &str =
    "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{{b,{11,13}},1},p0_drop{b}},0}}}";
const P0_S1_TAKE_SOURCE: &str =
    "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_take{{11,b},1}},37},1}}}";
const P0_S1_FAILURE_SOURCE: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_drop{p0_zero{sub{0,1}}},p0_field{{p0_drop{b},37},1}},1}}}";

fn p0_s1_source_module(source: &str) -> LirModule {
    let file = P0S1SourceFile::new(source);
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap();
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1b".into(), "native-r0".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            context,
            target,
            Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 4096,
                steps: 100_000,
            },
        )
        .expect("real P0-S1 source must reach the retained private native route")
}

fn p0_s1_interpreter(
    module: &LirModule,
    limits: Loom::lir::interpreter::InterpreterLimits,
) -> Result<(Interpreter<'_>, Loom::lir::ids::LirFunctionId, RuntimeValue), String> {
    // Preserve the R18 baseline initializer/capture contract for ordinary input.
    let Some(source) = &module.private_p0_s1 else {
        let initializer = module
            .functions
            .iter()
            .find(|(_, f)| {
                matches!(f.origin, FunctionOrigin::Source(_)) && f.abi_signature.params.is_empty()
            })
            .map(|(id, _)| id)
            .expect("source initializer");
        let mut interpreter = Interpreter::validate_with_limits(module, limits)?;
        let values = interpreter.call(initializer, &[])?;
        let RuntimeValue::Environment(environment) = values[0] else {
            return Err("source initializer did not return callable context".into());
        };
        let RuntimeValue::Function(entry) = interpreter.heap.environments[environment].captures[0]
        else {
            return Err("source callable has no function reference".into());
        };
        return Ok((interpreter, entry, RuntimeValue::Environment(environment)));
    };
    let initializer = source
        .roots()
        .first()
        .copied()
        .ok_or_else(|| "private source initializer is absent".to_string())?;
    let mut interpreter = Interpreter::validate_with_limits(module, limits)?;
    let profile = p0_s1_interpreter_profile(
        &interpreter,
        initializer,
        Loom::lir::types::P0S1Profile::single(0).unwrap(),
    );
    let initialized = interpreter.initialize_p0_s1_root(initializer, profile)?;
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        return Err("private initializer did not return the function/environment pair".into());
    };
    let entry = *entry;
    let environment = environment.clone();
    Ok((interpreter, entry, environment))
}

// Test adapter only: preserve the chosen store allowance/slack and fund R19's
// explicit Interpreter buffers. Native artifact profile operands stay unchanged.
fn p0_s1_interpreter_profile(
    interpreter: &Interpreter<'_>,
    entry: Loom::lir::ids::LirFunctionId,
    mut profile: Loom::lir::types::P0S1Profile,
) -> Loom::lir::types::P0S1Profile {
    let Ok(store) = Loom::lir::types::P0S1Profile::setup_request(profile.root_records) else {
        return profile;
    };
    // Ordinary/invalid entries retain their original profile and reach the actual
    // admission refusal; this helper mints no private family or runtime authority.
    let Ok(required) = interpreter.p0_s1_setup_request(entry, profile.root_records) else {
        return profile;
    };
    profile.setup_request_bytes = profile
        .setup_request_bytes
        .checked_add(required - store)
        .expect("explicit Interpreter test setup extent");
    profile
}

fn p0_s1_native(mut module: LirModule) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
    let target = module.selected_target.clone();
    let ordinary = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    // Core-only native-v2 fixtures need ordinary preparation; retained private
    // families always keep their exact private identity and explicit profile.
    let ordinary_preparation = module.private_p0_s1.is_none()
        && target == ordinary.clone().with_private_p0_s1_runtime().unwrap();
    if ordinary_preparation {
        module.selected_target = ordinary;
    }
    let (_, entry, _) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    if ordinary_preparation {
        module.selected_target = target.clone();
    }
    let private = module.private_p0_s1.is_some();
    let validated = OwnershipValidatedLirModule::validate(module).unwrap();
    let legal = if private {
        Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(validated, &target)
    } else {
        Loom::compiler::storage_legalizer::legalize_storage(validated, &target)
    }
    .unwrap();
    (native_jit::compile(legal).unwrap(), entry)
}

fn p0_s1_closed(receipt: Loom::lir::types::P0S1Receipt, published: u32) {
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (published, published, 0)
    );
    assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
    assert!(receipt.metadata_request_bytes > 0);
    assert_eq!(
        receipt.metadata_request_bytes,
        receipt.metadata_released_bytes
    );
}

#[test]
fn p0_s1_real_source_length_and_drop_interpreter_native() {
    let module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    for n in [0, 1, 4, 5] {
        let p = Loom::lir::types::P0S1Profile::single(n).unwrap();
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                p0_s1_interpreter_profile(&interpreter, entry, p),
            )
            .unwrap();
        assert_eq!(values[0].as_i64().unwrap(), n);
        p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    }
    let (artifact, native_entry) = p0_s1_native(module);
    for n in [0, 1, 4, 5] {
        let mut output = [NativeScalar::I64(-771)];
        let (outcome, receipt) = artifact
            .invoke_into_with_p0_s1_profile(
                native_entry,
                &[NativeScalar::I64(n)],
                &mut output,
                Loom::lir::types::P0S1Profile {
                    setup_request_bytes: 296,
                    initialization_words: n as u64 + 10,
                    terminal_records: 2,
                    ..Loom::lir::types::P0S1Profile::single(n).unwrap()
                },
            )
            .unwrap();
        assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
        assert_eq!(output, [NativeScalar::I64(n)]);
        p0_s1_closed(receipt, 1);
        assert_eq!(receipt.backing_allocations, u32::from(n != 0));
    }
}

#[test]
fn p0_s1_real_source_whole_right_pair_preserves_left_owner() {
    let module = p0_s1_source_module(P0_S1_PAIR_SOURCE);
    assert!(
        module
            .functions
            .values()
            .any(|f| f.instructions.values().any(|i| matches!(
                &i.operation,
                Instruction::P0Project {
                    field: 1,
                    owner: None,
                    ..
                }
            ) && i.results.len() == 2))
    );
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let p = Loom::lir::types::P0S1Profile::single(5).unwrap();
    let result = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            p0_s1_interpreter_profile(&interpreter, entry, p),
        )
        .unwrap();
    assert_eq!(
        result
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect::<Vec<_>>(),
        [11, 13]
    );
    p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    let (artifact, entry) = p0_s1_native(module);
    let mut output = [NativeScalar::I64(-771); 2];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: p.setup_request_bytes + 40,
                initialization_words: p.initialization_words + 10,
                terminal_records: p.terminal_records + 1,
                ..p
            },
        )
        .unwrap();
    assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
    assert_eq!(output, [NativeScalar::I64(11), NativeScalar::I64(13)]);
    p0_s1_closed(receipt, 1);
}

#[test]
fn p0_s1_real_source_take_transfers_once_and_preserves_scalar_remainder() {
    let module = p0_s1_source_module(P0_S1_TAKE_SOURCE);
    assert!(module.functions.values().any(|f| {
        f.instructions
            .values()
            .any(|i| matches!(i.operation, Instruction::P0Project { owner: Some(_), .. }))
    }));
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let p = Loom::lir::types::P0S1Profile::single(5).unwrap();
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(5)],
            p0_s1_interpreter_profile(&interpreter, entry, p),
        )
        .unwrap();
    assert_eq!(values[0].as_i64().unwrap(), 37);
    p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    let (artifact, entry) = p0_s1_native(module);
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: p.setup_request_bytes + 40,
                initialization_words: p.initialization_words + 10,
                terminal_records: p.terminal_records + 1,
                ..p
            },
        )
        .unwrap();
    assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
    assert_eq!(output, [NativeScalar::I64(37)]);
    p0_s1_closed(receipt, 1);
}

#[test]
fn p0_s1_real_source_refusal_keeps_output_and_releases_prior_owner() {
    let module = p0_s1_source_module(P0_S1_FAILURE_SOURCE);
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let p = Loom::lir::types::P0S1Profile {
        root_records: 2,
        setup_request_bytes: Loom::lir::types::P0S1Profile::setup_request(2).unwrap(),
        payload_request_bytes: 80,
        initialization_words: 10,
        terminal_records: 2,
    };
    assert!(
        interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(5)],
                p0_s1_interpreter_profile(&interpreter, entry, p)
            )
            .is_err()
    );
    p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    let (artifact, entry) = p0_s1_native(module);
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: p.setup_request_bytes + 40,
                initialization_words: p.initialization_words + 10,
                terminal_records: p.terminal_records + 1,
                ..p
            },
        )
        .unwrap();
    assert!(matches!(
        outcome,
        ExecutionOutcome::Trapped(NativeTrapCode::InvalidBounds)
    ));
    assert_eq!(output, [NativeScalar::I64(-771)]);
    p0_s1_closed(receipt, 1);
}

#[test]
fn p0_s1_real_source_fuel_cut_uses_terminal_reserve() {
    let module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    let mut cut_after_publication = false;
    let mut reached_success = false;
    for fuel in 1..=256 {
        let setup = p0_s1_interpreter(
            &module,
            Loom::lir::interpreter::InterpreterLimits {
                max_call_depth: 1024,
                max_steps: fuel,
            },
        );
        let (mut interpreter, entry, environment) = match setup {
            Ok(setup) => setup,
            Err(error) => {
                assert!(error.contains("StepLimit"));
                continue;
            }
        };
        let outcome = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment, RuntimeValue::I64(5)],
            p0_s1_interpreter_profile(
                &interpreter,
                entry,
                Loom::lir::types::P0S1Profile::single(5).unwrap(),
            ),
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(receipt.live_roots, 0);
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        if outcome.is_err() && receipt.published_roots == 1 {
            cut_after_publication = true;
            assert_eq!(receipt.released_roots, 1);
        }
        if let Ok(values) = outcome {
            assert_eq!(values[0].as_i64().unwrap(), 5);
            reached_success = true;
            break;
        }
    }
    assert!(cut_after_publication && reached_success);
}

#[test]
fn p0_s1_real_source_literals_and_shadowed_numeral_are_distinct() {
    for (source, expected) in [
        (
            "fn{main,{n},p0_field{{11,13},0}}",
            Loom::pcg::private_p0_s1::PrivateP0S1Operation::BorrowField0,
        ),
        (
            "fn{main,{n},p0_field{{11,13},1}}",
            Loom::pcg::private_p0_s1::PrivateP0S1Operation::BorrowField1,
        ),
    ] {
        let file = P0S1SourceFile::new(source);
        let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["codex".into(), "s1".into(), "literal-control".into()],
            vec!["main".into()],
            vec![],
        )
        .unwrap();
        let program = Linker::new()
            .link_p0_s1_monomorphic_with_source_identity(file.path(), context)
            .unwrap();
        assert!(program.module().graph.nodes.values().any(
            |n| matches!(n, Loom::pcg::private_p0_s1::PrivateP0MonoNode::P0 { operation, arity: 1 } if *operation == expected)
        ));
    }
    for source in [
        "fn{main,{n},p0_field{{11,13},n}}",
        "fn{main,{n},p0_field{{11,13},-1}}",
        "fn{main,{n},p0_field{{11,13},2}}",
        "fn{main,{0},p0_field{{11,13},0}}",
    ] {
        let file = P0S1SourceFile::new(source);
        assert!(
            Linker::new().link_p0_s1_bound(file.path()).is_err(),
            "selector unexpectedly accepted: {source}"
        );
    }
}

#[test]
fn p0_s1_real_source_generated_curry_census_and_ordinary_first_stop() {
    let file = P0S1SourceFile::new(P0_S1_LENGTH_SOURCE);
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1".into(), "curry-control".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let program = Linker::new()
        .link_p0_s1_monomorphic_with_source_identity(file.path(), context)
        .unwrap();
    let curry_count = program
        .module()
        .graph
        .nodes
        .values()
        .filter(|node| {
            matches!(
                node,
                Loom::pcg::private_p0_s1::PrivateP0MonoNode::Curry { .. }
            )
        })
        .count();
    assert!(
        curry_count >= 2,
        "main and let must retain real generated Curry nodes"
    );
    program.validate().unwrap();
    let error = Linker::new()
        .link_unclassified(file.path())
        .err()
        .expect("ordinary source must refuse private operations before Cat");
    let gate = error
        .downcast_ref::<Loom::compiler::errors::PrivateP0ProductionGateError>()
        .expect("ordinary first stop must be the typed private per-use gate");
    assert_eq!(gate.reason, Loom::compiler::errors::PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat);
    assert!(gate.operation.is_some());
    assert!(gate.bound_origin.is_some());
}

#[test]
fn p0_s1_real_source_overlap_and_owner_copy_are_refused() {
    let source = "fn{main,{n},let{b,p0_zero{n},p0_drop{p0_take{{b,b},0}}}}";
    let file = P0S1SourceFile::new(source);
    let _early_source_refusal = Linker::new()
        .link(file.path())
        .err()
        .expect("overlapping selected owner/remainder must refuse");
    // Source may refuse the duplicate before the LIR overlap diagnostic. Keep
    // that rejection, and target the exact overlap guard with a typed witness.
    let mut overlap = p0_s1_source_module(P0_S1_TAKE_SOURCE);
    Loom::lir::validator::LirValidator::validate(&overlap).unwrap();
    let (function, project) = overlap
        .functions
        .iter()
        .find_map(|(fid, f)| {
            f.instructions
                .iter()
                .find(|(_, i)| matches!(i.operation, Instruction::P0Project { owner: Some(_), .. }))
                .map(|(iid, _)| (fid, iid))
        })
        .unwrap();
    Loom::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
        &overlap, function, project,
    )
    .unwrap();
    let f = &overlap.functions[function];
    let Instruction::P0Project { values, .. } = &f.instructions[project].operation else {
        unreachable!()
    };
    let selected = values[0];
    let representation = f.values[selected].representation;
    let mut table = overlap.representations.to_builder();
    let schema = table
        .push_p0_logical_aggregate(
            smallvec::smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
            &[representation, representation],
            Loom::lir::module::OwnershipClass::Managed,
            overlap.selected_target.layout(),
        )
        .unwrap();
    overlap.representations = table.freeze().unwrap();
    let f = &mut overlap.functions[function];
    let Instruction::P0Project {
        source,
        schema: instruction_schema,
        values,
        ..
    } = &mut f.instructions[project].operation
    else {
        unreachable!()
    };
    *instruction_schema = schema;
    values[0] = selected;
    let bundle = &mut f.ownership_provenance.bundles[*source];
    bundle.representation = schema;
    bundle.values = [selected, selected].into_iter().collect();
    bundle.field_atoms = bundle
        .values
        .iter()
        .map(|v| f.values[*v].ownership_atom)
        .collect();
    let replay = Loom::lir::validator::LirValidator::validate(&overlap).unwrap_err();
    assert!(
        format!("{replay:#}").contains("private executable representation census changed"),
        "{replay:#}"
    );
    let error =
        Loom::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
            &overlap, function, project,
        )
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("overlaps the retained remainder"),
        "{error:#}"
    );
    let mut module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    Loom::lir::validator::LirValidator::validate(&module).unwrap();
    let (function, f) = module
        .functions
        .iter_mut()
        .find(|(_, f)| {
            f.instructions.values().any(|i| {
                matches!(
                    i.operation,
                    Instruction::P0S1 {
                        operation: Loom::lir::types::P0S1Operation::Drop,
                        ..
                    }
                )
            })
        })
        .unwrap();
    let (drop_id, owner) = f
        .instructions
        .iter()
        .find_map(|(id, i)| match i.operation {
            Instruction::P0S1 {
                operation: Loom::lir::types::P0S1Operation::Drop,
                input,
            } => Some((id, input)),
            _ => None,
        })
        .unwrap();
    let block = f
        .blocks
        .iter()
        .find(|(_, b)| b.instructions.contains(&drop_id))
        .map(|(id, _)| id)
        .unwrap();
    let representation = f.values[owner].representation;
    let position = f.blocks[block]
        .instructions
        .iter()
        .position(|id| *id == drop_id)
        .unwrap();
    let mut builder = LirFunctionBuilder::new(f);
    let retained = builder.append_instruction(
        block,
        Instruction::Retain { value: owner },
        &[representation],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    builder.set_value_ownership(
        retained,
        ValueOwnership::Owned {
            origin: Loom::lir::function::OwnedOrigin::Retain,
        },
    );
    let atom = builder
        .function_mut()
        .ownership_provenance
        .create_owned_atom(
            representation,
            Loom::lir::provenance::OwnershipAtomSource::Retain,
        );
    builder.function_mut().values[retained].ownership_atom = Some(atom).into();
    let retain = builder.function_mut().blocks[block]
        .instructions
        .pop()
        .unwrap();
    builder.function_mut().blocks[block]
        .instructions
        .insert(position, retain);
    let replay = Loom::lir::validator::LirValidator::validate(&module).unwrap_err();
    assert!(
        format!("{replay:#}").contains("private executable body census changed"),
        "{replay:#}"
    );
    let error =
        Loom::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
            &module, function, retain,
        )
        .unwrap_err();
    assert!(format!("{error:#}").contains("unique owner cannot be retained"));
}

#[test]
fn p0_s1_real_source_exact_and_one_short_native_accounts() {
    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    let p = Loom::lir::types::P0S1Profile {
        setup_request_bytes: 296,
        initialization_words: 15,
        terminal_records: 2,
        ..Loom::lir::types::P0S1Profile::single(5).unwrap()
    };
    for short in [
        Loom::lir::types::P0S1Profile {
            payload_request_bytes: p.payload_request_bytes - 1,
            ..p
        },
        Loom::lir::types::P0S1Profile {
            initialization_words: p.initialization_words - 1,
            ..p
        },
    ] {
        let mut output = [NativeScalar::I64(-771)];
        let (outcome, receipt) = artifact
            .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, short)
            .unwrap();
        assert!(matches!(outcome, ExecutionOutcome::Trapped(_)));
        assert_eq!(output, [NativeScalar::I64(-771)]);
        p0_s1_closed(receipt, 0);
        assert_eq!(receipt.backing_allocations, 0);
    }
    for short in [
        Loom::lir::types::P0S1Profile {
            setup_request_bytes: p.setup_request_bytes - 1,
            ..p
        },
        Loom::lir::types::P0S1Profile {
            terminal_records: p.terminal_records - 1,
            ..p
        },
    ] {
        let mut output = [NativeScalar::I64(-771)];
        assert!(
            artifact
                .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, short)
                .is_err()
        );
        assert_eq!(output, [NativeScalar::I64(-771)]);
    }
}

#[test]
fn p0_s1_real_source_partial_allocation_fault_is_handled() {
    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_allocation_fault(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: 296,
                initialization_words: 15,
                terminal_records: 2,
                ..Loom::lir::types::P0S1Profile::single(5).unwrap()
            },
        )
        .unwrap();
    assert!(matches!(
        outcome,
        ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory)
    ));
    assert_eq!(output, [NativeScalar::I64(-771)]);
    p0_s1_closed(receipt, 0);
    assert_eq!(
        (
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.initialized_bytes
        ),
        (1, 1, 40)
    );
}

#[test]
fn p0_s1_real_source_root_quota_does_not_recycle_after_drop() {
    // Main is the first declared root; binding reserves clean's forward reference.
    // R6 selected clean's initializer, so its measured 5/one-root result did not
    // establish CSE. Bind the root ordinal and its actual initializer/helper link.
    let source = "fn{main,{n},add{clean{n},clean{sub{n,1}}}}\nfn{clean,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}";
    let module = p0_s1_source_module(source);
    let private = module.private_p0_s1.as_ref().unwrap();
    let main_root = private.roots()[0];
    let (initializer, function) = module
        .functions
        .iter()
        .find(|(id, function)| *id == main_root && function.abi_signature.params.is_empty())
        .expect("first declared main root has its exact source initializer");
    assert_eq!(function.name.as_str(), "main");
    let first_initializer = *private.roots().first().unwrap();
    assert_eq!(first_initializer, initializer);
    let (_, expected_entry, _) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    assert!(function.instructions.values().any(|instruction| matches!(
        instruction.operation, Instruction::FunctionRef { function } if function == expected_entry)));
    assert!(
        matches!(
            module.functions[expected_entry].origin,
            FunctionOrigin::PrivateP0S1(_)
        ) && module.functions[expected_entry].calling_convention
            == Loom::lir::function::LirCallingConvention::ClosureEntry
            && private.closure_for_function(expected_entry).is_some()
    );
    assert!(
        module.functions[expected_entry]
            .instructions
            .values()
            .any(|instruction| matches!(instruction.operation, Instruction::IAddChecked { .. }))
    );
    assert!(
        module.functions[expected_entry]
            .instructions
            .values()
            .any(|instruction| matches!(instruction.operation, Instruction::ISubChecked { .. }))
    );
    let (artifact, entry) = p0_s1_native(module);
    assert_eq!(entry, expected_entry);
    let p = Loom::lir::types::P0S1Profile {
        root_records: 2,
        setup_request_bytes: Loom::lir::types::P0S1Profile::setup_request(2).unwrap() + 160,
        payload_request_bytes: 80,
        initialization_words: 50,
        terminal_records: 6,
    };
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, p)
        .unwrap();
    assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
    assert_eq!(output, [NativeScalar::I64(9)]);
    p0_s1_closed(receipt, 2);
    assert_eq!(receipt.initialized_bytes, 72);
    output[0] = NativeScalar::I64(-771);
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                root_records: 1,
                ..p
            },
        )
        .unwrap();
    assert_eq!(
        outcome,
        ExecutionOutcome::Trapped(NativeTrapCode::ExternalInputDecodingFailure)
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    p0_s1_closed(receipt, 1);
}

#[cfg(test)]
mod p0_s1_account_tests {
    use Loom::lir::types::{P0S1Failure, P0S1Profile, P0S1Store};

    #[test]
    fn new_zero_initializes_and_releases_real_backing() {
        for length in [0i64, 1, 4, 5] {
            let profile = P0S1Profile::single(length).unwrap();
            let mut store = P0S1Store::new(profile).unwrap();
            let owner = store.new_zero(length).unwrap();
            assert_eq!(
                store.initialized_words_for_test(owner).unwrap(),
                vec![0; length as usize]
            );
            assert_eq!(store.length(owner).unwrap(), length);
            store.release(owner).unwrap();
            assert_eq!(store.length(owner), Err(P0S1Failure::InvalidOwner));
            let receipt = store.finish();
            assert_eq!(
                (
                    receipt.published_roots,
                    receipt.released_roots,
                    receipt.live_roots
                ),
                (1, 1, 0)
            );
            assert_eq!(
                (
                    receipt.backing_allocations,
                    receipt.backing_deallocations,
                    receipt.initialized_bytes
                ),
                (
                    u32::from(length != 0),
                    u32::from(length != 0),
                    length as u64 * 8
                )
            );
            assert!(receipt.metadata_request_bytes > 0);
            assert_eq!(
                receipt.metadata_request_bytes,
                receipt.metadata_released_bytes
            );
        }
    }

    #[test]
    fn empty_still_funds_root_and_terminal_metadata() {
        let p = P0S1Profile::single(0).unwrap();
        assert!(p.setup_request_bytes > 0);
        assert_eq!(
            (
                p.payload_request_bytes,
                p.initialization_words,
                p.terminal_records
            ),
            (0, 0, 1)
        );
        let mut store = P0S1Store::new(p).unwrap();
        let owner = store.new_zero(0).unwrap();
        assert_eq!(store.length(owner).unwrap(), 0);
        assert!(store.initialized_words_for_test(owner).unwrap().is_empty());
        store.release(owner).unwrap();
        let receipt = store.finish();
        assert_eq!(
            (receipt.backing_allocations, receipt.backing_deallocations),
            (0, 0)
        );
        assert_eq!((receipt.published_roots, receipt.released_roots), (1, 1));
        assert!(receipt.metadata_released_bytes > 0);
    }

    #[test]
    fn setup_exact_and_one_short() {
        let exact = P0S1Profile::single(5).unwrap();
        assert!(P0S1Store::new(exact).is_ok());
        let short = P0S1Profile {
            setup_request_bytes: exact.setup_request_bytes - 1,
            ..exact
        };
        assert!(matches!(
            P0S1Store::new(short),
            Err(P0S1Failure::SetupBudget)
        ));
    }

    #[test]
    fn payload_exact_and_one_short() {
        let p = P0S1Profile::single(5).unwrap();
        let mut exact = P0S1Store::new(p).unwrap();
        exact.new_zero(5).unwrap();
        let mut short = P0S1Store::new(P0S1Profile {
            payload_request_bytes: p.payload_request_bytes - 1,
            ..p
        })
        .unwrap();
        assert_eq!(short.new_zero(5), Err(P0S1Failure::PayloadBudget));
        assert_eq!(short.finish().published_roots, 0);
        assert_eq!(exact.finish().released_roots, 1);
    }

    #[test]
    fn initialization_exact_and_one_short() {
        let p = P0S1Profile::single(5).unwrap();
        let mut exact = P0S1Store::new(p).unwrap();
        exact.new_zero(5).unwrap();
        let mut short = P0S1Store::new(P0S1Profile {
            initialization_words: 4,
            ..p
        })
        .unwrap();
        assert_eq!(short.new_zero(5), Err(P0S1Failure::InitializationBudget));
        assert_eq!(short.finish().backing_allocations, 0);
        assert_eq!(exact.finish().initialized_bytes, 40);
    }

    #[test]
    fn terminal_exact_and_one_short() {
        let p = P0S1Profile::single(5).unwrap();
        assert!(P0S1Store::new(p).is_ok());
        assert!(matches!(
            P0S1Store::new(P0S1Profile {
                terminal_records: 0,
                ..p
            }),
            Err(P0S1Failure::TerminalBudget)
        ));
    }

    #[test]
    fn roots_exact_and_one_short_leave_other_operands_funded() {
        let p = P0S1Profile {
            root_records: 2,
            setup_request_bytes: P0S1Profile::setup_request(2).unwrap(),
            payload_request_bytes: 80,
            initialization_words: 10,
            terminal_records: 2,
        };
        let mut exact = P0S1Store::new(p).unwrap();
        exact.new_zero(5).unwrap();
        exact.new_zero(5).unwrap();
        assert_eq!(exact.finish().released_roots, 2);
        let mut short = P0S1Store::new(P0S1Profile {
            root_records: 1,
            ..p
        })
        .unwrap();
        short.new_zero(5).unwrap();
        assert_eq!(short.new_zero(5), Err(P0S1Failure::RootBudget));
        assert_eq!(short.finish().released_roots, 1);
    }

    #[test]
    fn negative_and_addressability_overflow_publish_no_owner() {
        let p = P0S1Profile {
            payload_request_bytes: u64::MAX,
            initialization_words: u64::MAX,
            ..P0S1Profile::single(0).unwrap()
        };
        let mut store = P0S1Store::new(p).unwrap();
        assert_eq!(store.new_zero(-1), Err(P0S1Failure::InvalidLength));
        assert_eq!(store.new_zero(i64::MAX), Err(P0S1Failure::RequestOverflow));
        let receipt = store.finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.backing_allocations,
                receipt.released_roots
            ),
            (0, 0, 0)
        );
    }

    #[test]
    fn handled_after_allocation_failure_deallocates_before_publication() {
        let mut store = P0S1Store::new(P0S1Profile::single(5).unwrap()).unwrap();
        store.inject_after_allocation_failure();
        assert_eq!(store.new_zero(5), Err(P0S1Failure::Allocation));
        let receipt = store.finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (0, 0, 0)
        );
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (1, 1, 40)
        );
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
    }
}

#[test]
fn p0_s1_legacy_string_store_identity_refuses_before_typing() {
    let mut graph = Loom::pcg::arena::CatGraph::new();
    let root = graph.add_node(
        Loom::pcg::cat_node::CatNode::Primitive {
            name: "p0_zero".into(),
            arity: 1,
        },
        SourceAnchor::default(),
    );
    graph.mark_as_root(root);
    assert!(
        Loom::compiler::monomorphization::Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .is_err()
    );
}

#[test]
fn p0_s1_real_source_actual_captured_owner_stops_at_c1() {
    let source = "fn{main,{n},let{b,p0_zero{n},let{x,p0_length{b},p0_field{{x,p0_drop{b}},0}}}}";
    let file = P0S1SourceFile::new(source);
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1".into(), "r10-refusal".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap();
    let error = Linker::new()
        .link_p0_s1_transport_for_target(file.path(), context, target)
        .err()
        .expect("actual captured P0 owner must refuse");
    assert!(format!("{error:#}").contains("unsupported captured owner"));
}

#[test]
fn p0_s1_real_source_nominal_sequence_is_not_integer_arithmetic() {
    let source = "fn{main,{n},add{p0_zero{n},1}}";
    let file = P0S1SourceFile::new(source);
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1".into(), "r10-refusal".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let error = Linker::new()
        .link_p0_s1_solved_with_source_identity(file.path(), context)
        .err()
        .expect("nominal sequence must not unify with I64");
    let diagnostic = format!("{error:#}");
    assert!(
        diagnostic.contains("incompatible semantic types"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("P0I64Sequence") && diagnostic.contains("I64"),
        "{diagnostic}"
    );
    let positive = P0S1SourceFile::new("fn{main,{n},add{n,1}}");
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec![
            "codex".into(),
            "s1".into(),
            "r12-positive-arithmetic".into(),
        ],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    Linker::new()
        .link_p0_s1_solved_with_source_identity(positive.path(), context)
        .unwrap();
}

#[test]
fn p0_s1_real_source_managed_projection_loan_ends_before_drop() {
    let source =
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{p0_field{{b,37},0}},p0_drop{b}},0}}}";
    let module = p0_s1_source_module(source);
    assert!(
        module
            .functions
            .values()
            .any(|f| f.instructions.values().any(|i| matches!(
                &i.operation,
                Instruction::P0Project {
                    field: 0,
                    owner: None,
                    ..
                }
            ) && i
                .results
                .iter()
                .any(|v| matches!(f.values[*v].ownership, ValueOwnership::Borrowed { .. }))))
    );
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let profile = Loom::lir::types::P0S1Profile::single(4).unwrap();
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment, RuntimeValue::I64(4)],
            p0_s1_interpreter_profile(&interpreter, entry, profile),
        )
        .unwrap();
    assert_eq!(values[0].as_i64().unwrap(), 4);
    p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
    let (artifact, entry) = p0_s1_native(module);
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(4)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: profile.setup_request_bytes + 40,
                initialization_words: profile.initialization_words + 10,
                terminal_records: profile.terminal_records + 1,
                ..profile
            },
        )
        .unwrap();
    assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
    assert_eq!(output, [NativeScalar::I64(4)]);
    p0_s1_closed(receipt, 1);
}

#[test]
fn p0_s1_real_source_builtin_shadowing_retains_user_identity() {
    let file = P0S1SourceFile::new("fn{p0_zero,{n},add{n,1}}\nfn{main,{n},p0_zero{n}}");
    let program = Linker::new().link_unclassified(file.path()).unwrap();
    assert!(program.module().graph.nodes.values().any(|node| matches!(
        node,
        MonoCatNode::CatPrimitive {
            primitive: Loom::pcg::primitive::PrimitiveId::I64AddChecked,
            ..
        }
    )));
    let module = Linker::new().link(file.path()).unwrap();
    assert_eq!(
        module.selected_target.runtime_abi_identity(),
        &Loom::compiler::runtime_contract::RuntimeAbiIdentity::native_jit_baseline_v1()
    );
    assert!(
        !module
            .representations
            .entries
            .values()
            .any(|representation| representation.kind.is_p0_i64_sequence())
    );
}

#[test]
fn p0_s1_real_source_complete_projection_witness_rejects_tampering() {
    for mutation in 0..3 {
        let mut module = p0_s1_source_module(P0_S1_PAIR_SOURCE);
        Loom::lir::validator::LirValidator::validate(&module).unwrap();
        let (function, project) = module
            .functions
            .iter()
            .find_map(|(fid, f)| {
                f.instructions
                    .iter()
                    .find(|(_, i)| {
                        matches!(
                            i.operation,
                            Instruction::P0Project {
                                field: 1,
                                owner: None,
                                ..
                            }
                        ) && i.results.len() == 2
                    })
                    .map(|(iid, _)| (fid, iid))
            })
            .unwrap();
        Loom::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
            &module, function, project,
        )
        .unwrap();
        let f = &mut module.functions[function];
        let instruction = &mut f.instructions[project];
        let Instruction::P0Project {
            source,
            field,
            owner,
            values,
            ..
        } = &mut instruction.operation
        else {
            unreachable!()
        };
        let expected = match mutation {
            0 => {
                *field = 0;
                "selector identity disagrees"
            }
            1 => {
                *owner = Some(values[0]);
                "selector identity disagrees"
            }
            _ => {
                // R19's runtime operand list is selected-only. Tamper the full
                // source witness to exercise the original source/schema census.
                f.ownership_provenance.bundles[*source]
                    .values
                    .pop()
                    .unwrap();
                "source bundle/schema census differs"
            }
        };
        let replay = Loom::lir::validator::LirValidator::validate(&module).unwrap_err();
        let replay_expected = if mutation == 2 {
            "private executable ownership acquisition/drop plan changed"
        } else {
            "private executable instruction changed"
        };
        assert!(
            format!("{replay:#}").contains(replay_expected),
            "{replay:#}"
        );
        let error =
            Loom::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
                &module, function, project,
            )
            .unwrap_err();
        assert!(format!("{error:#}").contains(expected));
    }
}

#[test]
fn p0_s1_real_source_owner_result_has_no_scalar_host_export() {
    let module = p0_s1_source_module("fn{main,{n},p0_zero{n}}");
    let (artifact, entry) = p0_s1_native(module);
    let mut output = [NativeScalar::I64(-771)];
    assert!(
        artifact
            .invoke_into_with_p0_s1_profile(
                entry,
                &[NativeScalar::I64(4)],
                &mut output,
                Loom::lir::types::P0S1Profile::single(4).unwrap()
            )
            .is_err()
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
}

#[test]
fn p0_s1_real_source_unselected_profile_refuses_without_output() {
    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    let before = artifact.runtime_state();
    let mut output = [NativeScalar::I64(-771)];
    let error = artifact
        .invoke_into(entry, &[NativeScalar::I64(4)], &mut output)
        .unwrap_err();
    assert!(
        matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message == "private runtime ABI requires an explicit P0 profile before invocation")
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    assert_eq!(artifact.runtime_state(), before);
}

#[test]
fn p0_s1_account_invalid_and_discharged_handles_refuse_before_backing() {
    use Loom::lir::types::{P0S1Failure, P0S1Handle, P0S1Profile, P0S1Store};
    assert_eq!(P0S1Handle::decode(0), Err(P0S1Failure::InvalidOwner));
    assert_eq!(P0S1Handle::decode(2), Err(P0S1Failure::InvalidOwner));
    let mut store = P0S1Store::new(P0S1Profile::single(4).unwrap()).unwrap();
    let unknown = P0S1Handle::decode(3).unwrap();
    assert_eq!(store.length(unknown), Err(P0S1Failure::InvalidOwner));
    assert_eq!(store.release(unknown), Err(P0S1Failure::InvalidOwner));
    let owner = store.new_zero(4).unwrap();
    store.release(owner).unwrap();
    assert_eq!(store.release(owner), Err(P0S1Failure::InvalidOwner));
    let receipt = store.finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.backing_allocations,
            receipt.backing_deallocations
        ),
        (1, 1, 1, 1)
    );
}

#[test]
fn p0_s1_real_source_native_preflight_rejects_source_binding_tampering() {
    for mutation in 0..3 {
        let module = p0_s1_source_module(P0_S1_PAIR_SOURCE);
        let target = module.selected_target.clone();
        let mut legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        let (function_id, instruction_id) = legal
            .functions
            .iter()
            .find_map(|(fid, f)| {
                f.instructions
                    .iter()
                    .find(|(_, i)| {
                        matches!(
                            &i.operation,
                            Loom::lir::backend_legal::BackendInstruction::P0Project {
                                field: 1,
                                owner: None,
                                ..
                            }
                        ) && i.results.len() == 2
                    })
                    .map(|(iid, _)| (fid, iid))
            })
            .unwrap();
        let instruction = &mut legal.functions[function_id].instructions[instruction_id];
        let Loom::lir::backend_legal::BackendInstruction::P0Project {
            source,
            whole_values,
            values,
            owner,
            ..
        } = &mut instruction.operation
        else {
            unreachable!()
        };
        let expected = match mutation {
            0 => {
                whole_values.swap(1, 2);
                values.swap(0, 1);
                "source/value/atom binding differs"
            }
            1 => {
                *source = Loom::lir::ids::ValueBundleId::from_u32(u32::MAX - 1);
                "source bundle missing"
            }
            _ => {
                *owner = Some(whole_values[0]);
                "selector witness disagrees"
            }
        };
        let function = &legal.functions[function_id];
        let instruction = &function.instructions[instruction_id];
        let error = Loom::lir::backend_legal::validate_p0_backend_instruction(
            &legal,
            function,
            instruction,
        )
        .unwrap_err();
        assert!(format!("{error:#}").contains(expected));
        assert!(native_jit::compile(legal).is_err());
    }
}

#[test]
fn p0_s1_r6_post_legalization_constant_mutation_refuses_before_native_allocation() {
    use Loom::lir::backend_legal::BackendInstruction;

    let module = p0_s1_source_module(P0_S1_TAKE_SOURCE);
    let target = module.selected_target.clone();
    let mut legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    legal.validate_for_target(&target).unwrap();
    let (function, instruction) = legal
        .functions
        .iter()
        .find_map(|(id, function)| {
            function
                .instructions
                .iter()
                .find_map(|(instruction, data)| {
                    matches!(data.operation, BackendInstruction::IConst { value: 37 })
                        .then_some((id, instruction))
                })
        })
        .expect("the trusted source lowers its actual scalar 37");
    let data = &mut legal.functions[function].instructions[instruction];
    let BackendInstruction::IConst { value } = &mut data.operation else {
        unreachable!()
    };
    *value = 38;
    assert_eq!(
        legal.functions[function].instructions[instruction].operation,
        BackendInstruction::IConst { value: 38 }
    );
    let error = match native_jit::compile(legal) {
        Ok(_) => panic!("mutated private executable must refuse before JIT allocation"),
        Err(error) => error,
    };
    assert!(
        format!("{error:#}")
            .contains("private native executable body differs from trusted storage result")
    );
}

#[test]
fn p0_s1_r6_native_length_program_request_exact_one_short_and_cleanup() {
    use Loom::lir::types::P0S1Profile;

    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    // Independent native literals: sequence setup256 + RC(24+8+8)=296.
    // RC initialization: zero5 + header3 + prefix1 + scalar capture1=10.
    // The five sequence cells add5; sequence and RC terminal records are1+1.
    let exact = P0S1Profile {
        root_records: 1,
        setup_request_bytes: 296,
        payload_request_bytes: 40,
        initialization_words: 15,
        terminal_records: 2,
    };
    assert_eq!(
        artifact.p0_s1_native_request_for_test(entry, 1).unwrap(),
        (296, 10, 2)
    );
    let before = artifact.runtime_state();
    let mut output = [NativeScalar::I64(-771)];
    let mut short = exact;
    short.setup_request_bytes = 295;
    let error = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, short)
        .unwrap_err();
    assert!(
        matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message == "P0-S1 setup request is not funded")
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    assert_eq!(artifact.runtime_state(), before);

    short = exact;
    short.terminal_records = 1;
    let error = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, short)
        .unwrap_err();
    assert!(
        matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message == "P0-S1 terminal cleanup is not prepaid")
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    assert_eq!(artifact.runtime_state(), before);

    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, exact)
        .unwrap();
    assert_eq!(
        outcome,
        ExecutionOutcome::Returned(vec![NativeScalar::I64(5)])
    );
    assert_eq!(output, [NativeScalar::I64(5)]);
    p0_s1_closed(receipt, 1);
    assert_eq!(receipt.initialized_bytes, 40);
    let after = artifact.runtime_state();
    assert_eq!(after.live_objects, 0);
    assert_eq!(
        after.events[before.events.len()..]
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Allocate { .. }))
            .count(),
        1
    );
    assert_eq!(
        after.events[before.events.len()..]
            .iter()
            .filter(|event| matches!(event, NormalizedOwnershipEvent::Free { .. }))
            .count(),
        1
    );

    for (length, initialization, expected) in [
        (5, 14, NativeTrapCode::ExternalInputDecodingFailure),
        (-1, 15, NativeTrapCode::InvalidBounds),
    ] {
        let mut profile = exact;
        profile.initialization_words = initialization;
        output = [NativeScalar::I64(-771)];
        let (outcome, receipt) = artifact
            .invoke_into_with_p0_s1_profile(
                entry,
                &[NativeScalar::I64(length)],
                &mut output,
                profile,
            )
            .unwrap();
        assert_eq!(outcome, ExecutionOutcome::Trapped(expected));
        assert_eq!(output, [NativeScalar::I64(-771)]);
        assert_eq!(receipt.published_roots, receipt.released_roots);
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(receipt.live_roots, 0);
        assert_eq!(artifact.runtime_state().live_objects, 0);
    }
    artifact.fail_next_allocation();
    output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(5)], &mut output, exact)
        .unwrap();
    assert_eq!(
        outcome,
        ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory)
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    assert_eq!(receipt.published_roots, receipt.released_roots);
    assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
    assert_eq!(receipt.live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
}

#[test]
fn p0_s1_real_source_depth_refusal_uses_terminal_reserve() {
    let module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    let limits = Loom::lir::interpreter::InterpreterLimits {
        max_call_depth: 1,
        ..Loom::lir::interpreter::InterpreterLimits::default()
    };
    let (mut interpreter, entry, environment) = p0_s1_interpreter(&module, limits).unwrap();
    let error = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment, RuntimeValue::I64(4)],
            p0_s1_interpreter_profile(
                &interpreter,
                entry,
                Loom::lir::types::P0S1Profile::single(4).unwrap(),
            ),
        )
        .unwrap_err();
    assert!(error.contains("InterpreterRecursionLimit"));
    let receipt = interpreter.p0_s1_receipt().unwrap();
    // The constructor precedes the generated let helper's refused entry.
    // Terminal scope owns all committed internal roots; no host root is imported.
    p0_s1_closed(receipt, 1);
    assert_eq!(
        (receipt.backing_allocations, receipt.backing_deallocations),
        (1, 1)
    );
}

#[test]
fn p0_s1_r5_nominal_parameters_and_internal_nodes_reach_ssa() {
    let module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    assert!(
        module
            .functions
            .values()
            .any(|f| f.abi_signature.params.iter().any(|p| {
                module.representations.entries[p.representation]
                    .kind
                    .is_p0_i64_sequence()
                    && p.ownership == ParameterOwnership::Consumed
            }))
    );
    for expected in [
        Loom::lir::types::P0S1Operation::NewZero,
        Loom::lir::types::P0S1Operation::Length,
        Loom::lir::types::P0S1Operation::Drop,
    ] {
        assert!(module.functions.values().flat_map(|f| f.instructions.values()).any(|i| {
            matches!(i.operation, Instruction::P0S1 { operation, .. } if operation == expected)
        }));
    }
    Loom::lir::validator::LirValidator::validate(&module).unwrap();
}

#[test]
fn p0_s1_r5_raw_pointer_has_no_nominal_authority() {
    let mut structures = StructureGraph::new();
    // An unmarked carrier realized as a pointer: the split's form of a raw
    // Pointer scalar.
    let pointer = structures.nodes.push(ConcreteStructure::Carrier);
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    let mut table =
        Loom::lir::module::RepresentationTableBuilder::bootstrap(target.layout()).unwrap();
    let before = table.entries.len();
    assert!(matches!(
        RepresentationClassifier::classify_vector_element(
            pointer,
            &structures,
            &mut table,
            target.layout()
        ),
        Err(Loom::compiler::errors::ClassificationError::UnsupportedScalar)
    ));
    assert_eq!(table.entries.len(), before);
}

fn p0_s1_r5_run_product(
    source: &str,
    expected: &[i64],
    roots: u32,
    native_rc_delta: (u64, u64, u32),
) {
    let module = p0_s1_source_module(source);
    let profile = Loom::lir::types::P0S1Profile {
        root_records: roots,
        setup_request_bytes: Loom::lir::types::P0S1Profile::setup_request(roots).unwrap(),
        payload_request_bytes: u64::from(roots) * 40,
        initialization_words: u64::from(roots) * 5,
        terminal_records: roots,
    };
    let (mut interpreter, entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment, RuntimeValue::I64(5)],
            p0_s1_interpreter_profile(&interpreter, entry, profile),
        )
        .unwrap();
    assert_eq!(
        values
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect::<Vec<_>>(),
        expected
    );
    p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), roots);
    let (artifact, entry) = p0_s1_native(module);
    let mut output = vec![NativeScalar::I64(-771); expected.len()];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile {
                setup_request_bytes: profile.setup_request_bytes + native_rc_delta.0,
                initialization_words: profile.initialization_words + native_rc_delta.1,
                terminal_records: profile.terminal_records + native_rc_delta.2,
                ..profile
            },
        )
        .unwrap();
    assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
    assert_eq!(
        output,
        expected
            .iter()
            .map(|x| NativeScalar::I64(*x))
            .collect::<Vec<_>>()
    );
    p0_s1_closed(receipt, roots);
}

#[test]
fn p0_s1_r5_unit_left_and_right_are_whole_empty_fields() {
    for source in [
        "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},37},1}}",
        "fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}",
    ] {
        p0_s1_r5_run_product(source, &[37], 1, (0, 0, 0));
    }
}

#[test]
fn p0_s1_r5_all_zero_product_retains_both_logical_fields() {
    for field in [0, 1] {
        let source =
            "fn{main,{n},p0_field{{p0_drop{p0_zero{n}},p0_drop{p0_zero{sub{n,1}}}},FIELD}}"
                .replace("FIELD", &field.to_string());
        let module = p0_s1_source_module(&source);
        assert!(module.representations.entries.values().any(|r| {
            r.aggregate.as_ref().is_some_and(|a| {
                a.fields.len() == 2
                    && a.logical_field_ranges
                        .as_ref()
                        .is_some_and(|ranges| ranges.as_slice() == [0..0, 0..0])
            })
        }));
        p0_s1_r5_run_product(&source, &[], 2, (0, 0, 0));
    }
}

#[test]
fn p0_s1_r5_whole_left_pair_preserves_right_owner() {
    p0_s1_r5_run_product(
        "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{{{11,13},b},0},p0_drop{b}},0}}}",
        &[11, 13],
        1,
        (40, 10, 1),
    );
}

#[test]
fn p0_s1_r5_logical_range_mutation_is_refused_before_publication() {
    let module = p0_s1_source_module(P0_S1_PAIR_SOURCE);
    let schema = module
        .representations
        .entries
        .iter()
        .find_map(|(id, r)| {
            r.aggregate
                .as_ref()
                .is_some_and(|a| {
                    a.logical_field_ranges
                        .as_ref()
                        .is_some_and(|ranges| ranges.as_slice() == [0..1, 1..3])
                })
                .then_some(id)
        })
        .expect("real source must retain the asymmetric whole-field schema");
    for mutation in 0..3 {
        let mut table = module.representations.to_builder();
        let ranges = table.entries[schema]
            .aggregate
            .as_mut()
            .unwrap()
            .logical_field_ranges
            .as_mut()
            .unwrap();
        match mutation {
            0 => ranges[1].start = 0,
            1 => ranges[1].end = 2,
            _ => {
                ranges.pop();
            }
        }
        let error = table.freeze().unwrap_err();
        assert!(error.to_string().contains("logical field"));
    }
}

#[test]
fn p0_s1_r5_null_backing_result_counts_no_successful_acquisition() {
    use Loom::lir::types::{P0S1Failure, P0S1Profile, P0S1Store};
    for (payload, expected_denial) in [
        (40, P0S1Failure::PayloadBudget),
        (80, P0S1Failure::InitializationBudget),
    ] {
        let profile = P0S1Profile {
            root_records: 2,
            setup_request_bytes: P0S1Profile::setup_request(2).unwrap(),
            payload_request_bytes: payload,
            initialization_words: 5,
            terminal_records: 2,
        };
        let mut store = P0S1Store::new(profile).unwrap();
        store.inject_null_backing_result();
        assert_eq!(store.new_zero(5), Err(P0S1Failure::Allocation));
        assert_eq!(store.live_roots(), 0);
        assert_eq!(store.new_zero(1), Err(expected_denial));
        let empty = store.new_zero(0).unwrap();
        assert_eq!(store.new_zero(0), Err(P0S1Failure::RootBudget));
        store.release(empty).unwrap();
        let receipt = store.finish();
        assert_eq!(
            (
                receipt.backing_allocations,
                receipt.backing_deallocations,
                receipt.initialized_bytes
            ),
            (0, 0, 0)
        );
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (1, 1, 0)
        );
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        assert!(receipt.metadata_request_bytes > 0);
    }
}

#[test]
fn p0_s1_r5_two_statics_use_immortal_cleanup_without_a_p0_profile() {
    // The consumed callable must be a dynamic owner, as in wrap_consume.loom;
    // a static twice closure cannot satisfy that ownership convention.
    const SOURCE: &str = "fn{main,{x},apply{wrap_consume{make_adder{x}},x}}\nfn{apply,{f,arg},f{arg}}\nfn{wrap_consume,{f},fn{outer,{y},f{y}}}\nfn{make_adder,{x},fn{inner,{y},add{x,y}}}";
    for mode in 0..3 {
        // This is an ordinary core-only closure cleanup control. Select its
        // baseline authority at source entry, before any LIR/artifact exists.
        let file = P0S1SourceFile::new(SOURCE);
        let module = Linker::new()
            .link_for_target(
                file.path(),
                Loom::compiler::target_layout::SelectedTarget::bootstrap_host(),
            )
            .unwrap();
        assert_eq!(
            module.selected_target.runtime_abi_identity(),
            &Loom::compiler::runtime_contract::RuntimeAbiIdentity::native_jit_baseline_v1()
        );
        let initializer = module
            .functions
            .iter()
            .find(|(_, f)| f.name == "main" && f.abi_signature.params.is_empty())
            .map(|(id, _)| id)
            .unwrap();
        let target = module.selected_target.clone();
        let mut legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        assert_eq!(legal.static_environments.len(), 1);
        let second = legal
            .static_environments
            .push(Loom::lir::backend_legal::StaticEnvironment { payload_size: 0 });
        let mut changed = 0;
        for instruction in legal
            .functions
            .values_mut()
            .flat_map(|f| f.instructions.values_mut())
        {
            if let BackendInstruction::ImmortalStaticEnvironment { static_environment } =
                &mut instruction.operation
            {
                *static_environment = second;
                changed += 1;
            }
        }
        assert!(changed > 0);
        legal.validate_for_target(&target).unwrap();
        let static_site = legal
            .functions
            .iter()
            .find_map(|(function, f)| {
                f.instructions.iter().find_map(|(instruction, i)| {
                    matches!(
                        i.operation,
                        BackendInstruction::ImmortalStaticEnvironment { .. }
                    )
                    .then_some((function, instruction))
                })
            })
            .unwrap();
        let set_static = |legal: &mut Loom::lir::backend_legal::BackendLegalLirModule, id| {
            let BackendInstruction::ImmortalStaticEnvironment { static_environment } =
                &mut legal.functions[static_site.0].instructions[static_site.1].operation
            else {
                unreachable!()
            };
            *static_environment = id;
        };
        set_static(&mut legal, Loom::lir::ids::StaticEnvironmentId::from_u32(2));
        let error = legal.validate_for_target(&target).unwrap_err();
        assert!(
            format!("{error:#}")
                .contains("immortal environment reference has no artifact-owned singleton")
        );
        set_static(&mut legal, second);
        legal.validate_for_target(&target).unwrap();
        let artifact = native_jit::compile(legal).unwrap();
        let addresses = artifact.immortal_environment_addresses_for_test();
        assert_eq!(addresses.len(), 2);
        assert_eq!(
            addresses
                .iter()
                .filter(|address| **address & 1 != 0)
                .count(),
            1
        );
        // Exercise the actual imported release callback for both emitted
        // addresses, including the odd one, in an invocation with no P0 store.
        let before_release = artifact.runtime_state();
        artifact.release_immortal_environments_for_test();
        assert_eq!(artifact.runtime_state(), before_release);
        let main = match artifact.create_closure(initializer, &[]).unwrap() {
            NativeClosureOutcome::Returned(main) => main,
            NativeClosureOutcome::Trapped(trap) => panic!("initializer trapped: {trap:?}"),
        };
        match mode {
            0 => assert_eq!(
                main.invoke(&[NativeScalar::I64(5)]).unwrap(),
                ExecutionOutcome::Returned(vec![NativeScalar::I64(10)])
            ),
            1 => {
                artifact.fail_next_allocation();
                assert_eq!(
                    main.invoke(&[NativeScalar::I64(5)]).unwrap(),
                    ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory)
                );
            }
            _ => {
                artifact.set_debug_recursion_limit(Some(1));
                assert_eq!(
                    main.invoke(&[NativeScalar::I64(5)]).unwrap(),
                    ExecutionOutcome::Trapped(NativeTrapCode::RecursionLimit)
                );
                artifact.set_debug_recursion_limit(None);
            }
        }
        drop(main);
        assert_eq!(artifact.runtime_state().live_objects, 0);
        assert_eq!(artifact.runtime_state().live_roots, 0);
    }
}

#[test]
fn p0_s1_r6_overlapping_immortal_owner_domain_refuses_profile_admission() {
    use Loom::lir::types::{P0S1Failure, P0S1Profile};
    // C191-1's exact example, plus the first owner word. The profile covers
    // possible owner words, so refusal does not depend on allocation order.
    for (address, capacity) in [(0x10001usize, 32769u32), (1, 1)] {
        let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
        artifact.register_immortal_environment_for_test(address);
        let profile = P0S1Profile {
            root_records: capacity,
            setup_request_bytes: P0S1Profile::setup_request(capacity).unwrap(),
            payload_request_bytes: 0,
            initialization_words: 0,
            terminal_records: capacity,
        };
        let before = artifact.runtime_state();
        let mut output = [NativeScalar::I64(-771)];
        let error = artifact
            .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(0)], &mut output, profile)
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("invalid or already discharged owner")
        );
        assert_eq!(output, [NativeScalar::I64(-771)]);
        assert_eq!(artifact.runtime_state(), before);
        for p0_first in [false, true] {
            assert_eq!(
                artifact.p0_s1_mixed_releases_for_test(profile, p0_first),
                Err(P0S1Failure::InvalidOwner)
            );
        }
    }
}

#[test]
fn p0_s1_r6_disjoint_mixed_release_entrances_close_at_exact_domain_edge() {
    use Loom::lir::types::P0S1Profile;
    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    // The odd sentinel's ordinal is the first excluded word at capacity 32768.
    // The even sentinel cannot be any P0 owner word.
    artifact.register_immortal_environment_for_test(0x10001);
    artifact.register_immortal_environment_for_test(0x10000);
    let profile = P0S1Profile {
        root_records: 32768,
        setup_request_bytes: P0S1Profile::setup_request(32768).unwrap() + 40,
        payload_request_bytes: 0,
        initialization_words: 10,
        terminal_records: 32769,
    };
    for p0_first in [false, true] {
        let before = artifact.runtime_state();
        let receipt = artifact
            .p0_s1_mixed_releases_for_test(profile, p0_first)
            .unwrap();
        p0_s1_closed(receipt, 1);
        assert_eq!(receipt.backing_allocations, 0);
        assert_eq!(artifact.runtime_state(), before);
    }
    let mut output = [NativeScalar::I64(-771)];
    let (outcome, receipt) = artifact
        .invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(0)], &mut output, profile)
        .unwrap();
    assert_eq!(
        outcome,
        ExecutionOutcome::Returned(vec![NativeScalar::I64(0)])
    );
    assert_eq!(output, [NativeScalar::I64(0)]);
    p0_s1_closed(receipt, 1);
}

#[test]
fn p0_s1_r6_odd_immortal_cleanup_without_profile_keeps_caller_output() {
    let (artifact, entry) = p0_s1_native(p0_s1_source_module(P0_S1_LENGTH_SOURCE));
    artifact.register_immortal_environment_for_test(0x10001);
    let before = artifact.runtime_state();
    artifact.release_immortal_environments_for_test();
    assert_eq!(artifact.runtime_state(), before);
    let mut output = [NativeScalar::I64(-771)];
    let error = artifact
        .invoke_into(entry, &[NativeScalar::I64(0)], &mut output)
        .unwrap_err();
    assert!(
        matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message == "private runtime ABI requires an explicit P0 profile before invocation")
    );
    assert_eq!(output, [NativeScalar::I64(-771)]);
    let after = artifact.runtime_state();
    assert_eq!(after.live_objects, before.live_objects);
    assert_eq!(after.live_roots, before.live_roots);
}

#[test]
fn p0_s1_r7_real_binding_private_membership_and_typed_gate_frontier() {
    use Loom::compiler::errors::{PrivateP0ProductionGateError, PrivateP0ProductionGateReason};
    use Loom::pcg::private_p0_s1::{PrivateP0BindingIdentity, PrivateP0S1Operation as P};
    for (source, operation) in [
        ("fn{main,{n},p0_zero{n}}", P::NewZero),
        ("fn{main,{n},p0_length{n}}", P::Length),
        ("fn{main,{n},p0_drop{n}}", P::Drop),
        ("fn{main,{n},p0_field{{n,1},0}}", P::BorrowField0),
        ("fn{main,{n},p0_field{{n,1},1}}", P::BorrowField1),
        ("fn{main,{n},p0_take{{n,1},0}}", P::TakeField0),
        ("fn{main,{n},p0_take{{n,1},1}}", P::TakeField1),
    ] {
        let file = P0S1SourceFile::new(source);
        let bound = Linker::new().link_p0_s1_bound(file.path()).unwrap();
        assert_eq!(bound.uses().len(), 1);
        assert_eq!(
            bound.uses()[0].identity,
            PrivateP0BindingIdentity::Resolved(operation)
        );
        let error =
            Loom::compiler::private_p0_s1::check_production_bound(bound.bound()).unwrap_err();
        let typed = error
            .downcast_ref::<PrivateP0ProductionGateError>()
            .expect("typed pre-Cat gate");
        assert_eq!(
            typed.reason,
            PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat
        );
        assert_eq!(typed.operation, Some(operation));
        assert_eq!(typed.bound_origin, Some(bound.uses()[0].bound_origin));
    }
}

#[test]
fn p0_s1_r7_binding_gate_keeps_unused_use_and_lexical_shadowing() {
    let file = P0S1SourceFile::new("fn{unused,{n},p0_zero{n}}\nfn{main,{n},n}");
    let bound = Linker::new().link_p0_s1_bound(file.path()).unwrap();
    assert_eq!(bound.uses().len(), 1);
    assert!(Loom::compiler::private_p0_s1::check_production_bound(bound.bound()).is_err());
    let file = P0S1SourceFile::new("fn{p0_zero,{n},add{n,1}}\nfn{main,{n},p0_zero{n}}");
    let bound = Linker::new().link_p0_s1_bound(file.path()).unwrap();
    assert!(bound.uses().is_empty());
    Loom::compiler::private_p0_s1::check_production_bound(bound.bound()).unwrap();
}

#[test]
fn p0_s1_r7_private_runtime_identity_refuses_baseline_at_logical_and_backend_boundaries() {
    let mut module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    assert!(
        module
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(Loom::lir::types::P0S1Profile::PROTOCOL_VERSION)
    );
    let target = module.selected_target.clone();
    let legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let mut wrong_legal = legal;
    wrong_legal.selected_target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    let wrong_target = wrong_legal.selected_target.clone();
    let error = wrong_legal.validate_for_target(&wrong_target).unwrap_err();
    assert!(format!("{error:#}").contains("exact private runtime ABI identity"));
    assert!(native_jit::compile(wrong_legal).is_err());

    module = p0_s1_source_module(P0_S1_LENGTH_SOURCE);
    Loom::lir::validator::LirValidator::validate(&module).unwrap();
    Loom::lir::validator::LirValidator::validate_private_p0_s1_runtime_guard_for_test(&module)
        .unwrap();
    module.selected_target = wrong_target;
    let replay = Loom::lir::validator::LirValidator::validate(&module).unwrap_err();
    assert!(
        format!("{replay:#}").contains(
            "private runtime consumer target differs from complete retained v2/native identity"
        ),
        "{replay:#}"
    );
    let error =
        Loom::lir::validator::LirValidator::validate_private_p0_s1_runtime_guard_for_test(&module)
            .unwrap_err();
    assert!(format!("{error:#}").contains("exact private runtime ABI identity"));
}

#[test]
fn p0_s1_r7_baseline_artifact_refuses_private_profile_before_state_or_output_change() {
    let file = P0S1SourceFile::new("fn{main,{n},add{n,0}}");
    let module = Linker::new().link(file.path()).unwrap();
    let (mut interpreter, interpreted_entry, environment) = p0_s1_interpreter(
        &module,
        Loom::lir::interpreter::InterpreterLimits::default(),
    )
    .unwrap();
    let arguments = [environment, RuntimeValue::I64(5)];
    assert!(interpreter.p0_s1_receipt().is_none());
    let error = interpreter
        .execute_with_p0_s1_profile(
            interpreted_entry,
            &arguments,
            Loom::lir::types::P0S1Profile::single(0).unwrap(),
        )
        .unwrap_err();
    assert!(error.contains("exact private runtime ABI identity"));
    assert!(interpreter.p0_s1_receipt().is_none());
    assert_eq!(
        interpreter.call(interpreted_entry, &arguments).unwrap()[0]
            .as_i64()
            .unwrap(),
        5
    );
    drop(interpreter);
    let (artifact, entry) = p0_s1_native(module);
    assert_eq!(
        artifact.target().runtime_abi_identity(),
        &Loom::compiler::runtime_contract::RuntimeAbiIdentity::native_jit_baseline_v1()
    );
    let before = artifact.runtime_state();
    let mut output = [NativeScalar::I64(0x1777)];
    let error = artifact
        .invoke_into_with_p0_s1_profile(
            entry,
            &[NativeScalar::I64(5)],
            &mut output,
            Loom::lir::types::P0S1Profile::single(0).unwrap(),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        native_jit::NativeJitError::InvalidInvocation(_)
    ));
    assert_eq!(output, [NativeScalar::I64(0x1777)]);
    assert_eq!(artifact.runtime_state(), before);
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(5)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(5)])
    );
}

#[test]
fn p0_s1_r8_ordinary_gate_refuses_resolved_unused_and_bare_uses() {
    use Loom::compiler::errors::{PrivateP0ProductionGateError, PrivateP0ProductionGateReason};
    use Loom::pcg::private_p0_s1::{PrivateP0BindingIdentity as B, PrivateP0S1Operation as P};
    for (source, identity) in [
        ("fn{main,{n},p0_zero{n}}", B::Resolved(P::NewZero)),
        ("fn{main,{n},p0_length{n}}", B::Resolved(P::Length)),
        ("fn{main,{n},p0_drop{n}}", B::Resolved(P::Drop)),
        (
            "fn{main,{n},p0_field{{n,1},0}}",
            B::Resolved(P::BorrowField0),
        ),
        (
            "fn{main,{n},p0_field{{n,1},1}}",
            B::Resolved(P::BorrowField1),
        ),
        ("fn{main,{n},p0_take{{n,1},0}}", B::Resolved(P::TakeField0)),
        ("fn{main,{n},p0_take{{n,1},1}}", B::Resolved(P::TakeField1)),
        (
            "fn{unused,{n},p0_zero{n}}\nfn{main,{n},add{n,1}}",
            B::Resolved(P::NewZero),
        ),
        ("fn{main,{},p0_field}", B::UnspecializedField),
        ("fn{main,{},p0_take}", B::UnspecializedTake),
    ] {
        let file = P0S1SourceFile::new(source);
        let error = Linker::new()
            .link_unclassified(file.path())
            .err()
            .expect("ordinary route refuses the retained private source identity");
        let gate = error
            .downcast_ref::<PrivateP0ProductionGateError>()
            .expect("typed per-use gate, before any production Cat/Mono creation");
        assert_eq!(
            gate.reason,
            PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat
        );
        assert_eq!(gate.binding_identity, identity);
        assert!(gate.bound_origin.is_some());
    }
}

#[test]
fn p0_s1_r8_direct_elaboration_and_legacy_cat_are_typed_refusals() {
    use Loom::compiler::categorical_elaboration::{ElaborationError, elaborate};
    use Loom::compiler::errors::{PrivateP0ProductionGateError, PrivateP0ProductionGateReason};
    let file = P0S1SourceFile::new("fn{main,{n},p0_zero{n}}");
    let bound = Linker::new().link_p0_s1_bound(file.path()).unwrap();
    let error = elaborate(bound.bound())
        .err()
        .expect("direct entry cannot bypass the source gate");
    assert!(matches!(
        error,
        ElaborationError::PrivateP0ProductionGate(_)
    ));
    let mut graph = Loom::pcg::arena::CatGraph::new();
    let id = graph.add_node(
        Loom::pcg::cat_node::CatNode::Primitive {
            name: "p0_zero".into(),
            arity: 1,
        },
        Loom::pcg::arena::SourceAnchor::Synthetic,
    );
    graph.mark_as_root(id);
    let error = Loom::compiler::monomorphization::Monomorphizer::new()
        .monomorphize(&graph, Loom::structure_graph::StructureGraph::new())
        .err()
        .expect("legacy raw Cat cannot introduce a private member into production Mono");
    let gate = error
        .downcast_ref::<PrivateP0ProductionGateError>()
        .unwrap();
    assert_eq!(
        gate.reason,
        PrivateP0ProductionGateReason::LegacyPrivatePrimitiveWithoutBoundIdentity
    );
    assert!(gate.bound_origin.is_none());
}

#[test]
fn p0_s1_r8_old_only_and_shadowed_sources_keep_baseline_native_contract() {
    for source in [
        "fn{main,{n},add{n,1}}",
        "fn{main,{n},p0_zero{n}}\nfn{p0_zero,{n},add{n,1}}",
        "fn{main,{n},p0_length{n}}\nfn{p0_length,{n},add{n,1}}",
        "fn{main,{n},p0_drop{n}}\nfn{p0_drop,{n},add{n,1}}",
        "fn{main,{n},p0_field{n}}\nfn{p0_field,{n},add{n,1}}",
        "fn{main,{n},p0_take{n}}\nfn{p0_take,{n},add{n,1}}",
    ] {
        let file = P0S1SourceFile::new(source);
        let module = Linker::new().link(file.path()).unwrap();
        assert_eq!(
            module.selected_target.runtime_abi_identity(),
            &Loom::compiler::runtime_contract::RuntimeAbiIdentity::native_jit_baseline_v1()
        );
        assert!(
            !module
                .representations
                .entries
                .values()
                .any(|r| r.kind.is_p0_i64_sequence())
        );
        let (artifact, entry) = p0_s1_native(module);
        assert_eq!(
            artifact.invoke(entry, &[NativeScalar::I64(5)]).unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(6)])
        );
    }
}

#[test]
fn p0_s1_r8_private_cat_preserves_real_generated_curry_and_operations() {
    use Loom::pcg::private_p0_s1::{PrivateP0CatNode, PrivateP0S1Operation as P};
    let file = P0S1SourceFile::new(P0_S1_LENGTH_SOURCE);
    let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1".into(), "r8".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let program = Linker::new()
        .link_p0_s1_categorical_with_source_identity(file.path(), context)
        .unwrap();
    let graph = program.graph();
    assert!(
        graph
            .nodes
            .values()
            .filter(|node| matches!(node, PrivateP0CatNode::Curry { .. }))
            .count()
            >= 2
    );
    assert!(!graph.generated_let_bindings.is_empty());
    assert!(!graph.source_entries.is_empty());
    for operation in [P::NewZero, P::Length, P::Drop, P::BorrowField0] {
        assert!(graph.nodes.values().any(|node| matches!(node,
            PrivateP0CatNode::P0 { operation: actual, arity: 1 } if *actual == operation)));
    }
    assert!(!program.source().uses().is_empty());
    assert!(!program.flow_bound().roots.is_empty());
    graph
        .validate_private_occurrences(program.source())
        .unwrap();
    for (id, node) in graph.nodes.iter() {
        if let PrivateP0CatNode::P0 { operation, .. } = node {
            let origin = graph.private_bound_origins[id].expect("actual retained Bound occurrence");
            let use_ = program
                .source()
                .uses()
                .iter()
                .find(|use_| use_.bound_origin == origin)
                .unwrap();
            assert_eq!(
                use_.identity,
                Loom::pcg::private_p0_s1::PrivateP0BindingIdentity::Resolved(*operation)
            );
            assert_eq!(graph.provenance.get(id), Some(&use_.source_anchor));
        }
    }
    let operation = graph
        .nodes
        .iter()
        .find(|(_, node)| matches!(node, PrivateP0CatNode::P0 { .. }))
        .unwrap()
        .0;
    let mut missing = graph.clone();
    missing.private_bound_origins[operation] = None;
    assert!(
        missing
            .validate_private_occurrences(program.source())
            .is_err()
    );
    let mut foreign = graph.clone();
    foreign.private_bound_origins[operation] = Some(Loom::pcg::ids::BoundId::from_u32(999999));
    assert!(
        foreign
            .validate_private_occurrences(program.source())
            .is_err()
    );
    let other = graph
        .nodes
        .iter()
        .find(|(id, node)| {
            graph.private_bound_origins[*id] != graph.private_bound_origins[operation]
                && matches!(node, PrivateP0CatNode::P0 { .. })
        })
        .unwrap()
        .0;
    let mut substituted = graph.clone();
    substituted.private_bound_origins[operation] = graph.private_bound_origins[other];
    assert!(
        substituted
            .validate_private_occurrences(program.source())
            .is_err()
    );
    let mut changed_anchor = graph.clone();
    assert_ne!(
        graph.provenance[operation],
        Loom::pcg::arena::SourceAnchor::Synthetic
    );
    changed_anchor.provenance[operation] = Loom::pcg::arena::SourceAnchor::Synthetic;
    assert!(
        changed_anchor
            .validate_private_occurrences(program.source())
            .is_err()
    );
    let error = Linker::new().link_unclassified(file.path()).err().unwrap();
    assert!(
        error
            .downcast_ref::<Loom::compiler::errors::PrivateP0ProductionGateError>()
            .is_some()
    );
}

#[test]
fn p0_s1_r8_imported_unused_private_use_is_gated() {
    use Loom::compiler::errors::{PrivateP0ProductionGateError, PrivateP0ProductionGateReason};
    use Loom::pcg::private_p0_s1::{PrivateP0BindingIdentity as B, PrivateP0S1Operation as P};
    use std::io::Write;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let stem = format!("s1r8dep{}_{}", std::process::id(), nonce);
    let dependency = P0S1SourceFile(std::env::temp_dir().join(format!("{stem}.loom")));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&dependency.0)
        .unwrap();
    file.write_all(b"fn{unused_private,{n},p0_zero{n}}")
        .unwrap();
    drop(file);
    let entry = P0S1SourceFile::new(&format!("import {stem}\nfn{{main,{{n}},add{{n,1}}}}"));
    let resolver = Loom::compiler::ModuleResolver::with_search_paths(vec![
        entry.0.parent().unwrap().to_path_buf(),
    ]);
    let error = Linker::with_resolver(resolver)
        .link_unclassified(entry.path())
        .err()
        .expect("whole-module retained imported private use must be gated even when unused");
    let gate = error
        .downcast_ref::<PrivateP0ProductionGateError>()
        .expect("the dependency's real bound identity reaches the typed gate");
    assert_eq!(
        gate.reason,
        PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat
    );
    assert_eq!(gate.binding_identity, B::Resolved(P::NewZero));
    assert!(gate.bound_origin.is_some());
}

#[test]
fn p0_s1_r8_literal_and_comment_spellings_are_not_private_uses() {
    for source in [
        "// p0_zero p0_field p0_take\nfn{main,{n},add{n,1}}",
        "/* p0_length p0_drop */\nfn{main,{n},add{n,1}}",
        "fn{main,{},\"p0_zero p0_field p0_take\"}",
    ] {
        let file = P0S1SourceFile::new(source);
        let private_bound = Linker::new().link_p0_s1_bound(file.path()).unwrap();
        assert!(private_bound.uses().is_empty());
        assert!(
            Loom::compiler::private_p0_s1::first_production_gate_error(private_bound.bound())
                .unwrap()
                .is_none()
        );
    }
}

#[test]
fn p0_s1_r12_v2_artifact_refuses_unprofiled_scalar_and_packed_entries() {
    // A core-only source artifact isolates the real v2 invocation boundary.
    // This is not evidence that the owning private frontend route is complete.
    let (artifact, entry) = p0_s1_native(p0_s1_source_module("fn{main,{n},add{n,0}}"));
    assert!(
        artifact
            .target()
            .runtime_abi_identity()
            .supports_private_p0_s1(Loom::lir::types::P0S1Profile::PROTOCOL_VERSION)
    );
    let before = artifact.runtime_state();
    let reason = |error| {
        assert!(
            matches!(error, native_jit::NativeJitError::InvalidInvocation(ref message)
        if message == "private runtime ABI requires an explicit P0 profile before invocation")
        )
    };
    let mut output = [NativeScalar::I64(-712)];
    reason(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(5)], &mut output)
            .err()
            .expect("unprofiled scalar entry"),
    );
    assert_eq!(output, [NativeScalar::I64(-712)]);
    assert_eq!(artifact.runtime_state(), before);
    reason(
        artifact
            .invoke(entry, &[NativeScalar::I64(5)])
            .err()
            .expect("unprofiled allocating scalar entry"),
    );
    assert_eq!(artifact.runtime_state(), before);
    reason(
        artifact
            .invoke_with_arguments(
                entry,
                &[native_jit::NativeArgument::Scalar(NativeScalar::I64(5))],
            )
            .err()
            .expect("unprofiled packed entry"),
    );
    assert_eq!(artifact.runtime_state(), before);
    reason(
        artifact
            .create_closure(entry, &[NativeScalar::I64(5)])
            .err()
            .expect("unprofiled closure entry"),
    );
    assert_eq!(artifact.runtime_state(), before);
    reason(
        artifact
            .create_closure_with_arguments(
                entry,
                &[native_jit::NativeArgument::Scalar(NativeScalar::I64(5))],
            )
            .err()
            .expect("unprofiled packed closure entry"),
    );
    assert_eq!(artifact.runtime_state(), before);
}

/// S2b R0 mechanism controls. These call a proposed private helper directly;
/// they are not generated native-source execution or native S2 acceptance.
#[cfg(target_pointer_width = "64")]
mod s2b_r0 {
    use super::*;
    use Loom::codegen::native_jit::{
        NativePreparedS2, NativeS2CaptureDescriptor, native_s2_call,
    };
    use Loom::lir::ids::ClosureLayoutId;
    use Loom::lir::interpreter::P0S2PrefixTrace;
    use Loom::lir::types::p0_s2::P0S2Failure;
    use Loom::lir::types::{P0S1Failure, P0S1Profile};
    use std::cell::Cell;

    // Independent native literals. No implementation meter sets these operands.
    const EXACT: P0S1Profile = P0S1Profile {
        root_records: 3,
        setup_request_bytes: 648,
        payload_request_bytes: 96,
        initialization_words: 66,
        terminal_records: 5,
    };
    const TASK: [i64; 4] = [11, 23, 37, 41];
    const Q: [i64; 4] = [2, 1, 0, 73];
    const SITES: [u8; 6] = [0, 1, 5, 6, 7, 8];
    pub(super) const NO_LOOP: &str = concat!(
        "fn{main,{n},let{b,",
        "p0_write{p0_zero{n},p0_task_read{p0_import{1},1},p0_task_read{p0_import{1},3}},",
        "p0_field{{",
        "add{p0_task_read{p0_import{0},p0_task_read{p0_import{1},0}},",
        "add{mul{p0_read{b,p0_task_read{p0_import{1},1}},100},",
        "mul{p0_read{b,p0_task_read{p0_import{1},2}},10000}}},",
        "p0_drop{b}},0}}}"
    );

    fn descriptor() -> NativeS2CaptureDescriptor {
        NativeS2CaptureDescriptor::scalar(ClosureLayoutId::from_u32(0))
    }

    fn prepared<'o>(
        p: P0S1Profile,
        t: &[i64],
        q: &[i64],
        n: i64,
        trace: &'o Cell<P0S2PrefixTrace>,
    ) -> NativePreparedS2<'o> {
        NativePreparedS2::prepare_observed(p, [t, q], n, 4, descriptor(), None, trace)
            .unwrap_or_else(|(e, _)| panic!("native core preparation: {e}"))
    }

    fn call(state: &mut NativePreparedS2<'_>, op: i32, a: i64, b: i64, c: i64) -> Result<i64, i32> {
        let mut out = -923;
        let status =
            unsafe { native_s2_call(std::ptr::from_mut(state).cast(), op, a, b, c, &mut out) };
        if status == 0 {
            Ok(out)
        } else {
            assert_eq!(out, -923);
            Err(status)
        }
    }

    fn closed(trace: &Cell<P0S2PrefixTrace>) {
        let value = trace.get();
        for record in &value.records {
            assert_eq!(record.acquired, record.released);
            if record.acquired == 1 {
                assert_ne!(record.identity, 0);
                assert_eq!(record.identity, record.release_identity);
                assert!(record.request_known);
            }
        }
    }

    fn no_loop_core(t: &[i64], q: &[i64], n: i64, p: P0S1Profile, expected: i64) {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let input_identity = (t.as_ptr(), q.as_ptr());
        let originals = (t.to_vec(), q.to_vec()); // pre-entry external test baseline
        let mut owner = prepared(p, t, q, n, &trace);
        let secured = trace.get();
        assert_eq!((secured.attempt_count, secured.acquisition_count), (6, 6));
        for (site, bytes) in [
            (0, 128),
            (1, 40),
            (5, 96),
            (6, t.len() * 8),
            (7, q.len() * 8),
            (8, n as usize * 8),
        ] {
            let record = secured.records[site];
            assert_eq!((record.requested_bytes, record.alignment), (bytes, 8));
        }
        let tickets_before = owner.ticket_census_for_test();
        let task = call(&mut owner, 0, 0, 0, 0).unwrap();
        let query = call(&mut owner, 0, 1, 0, 0).unwrap();
        for _ in 0..8 {
            assert_eq!(call(&mut owner, 0, 0, 0, 0), Ok(task));
            assert_eq!(call(&mut owner, 0, 1, 0, 0), Ok(query));
        }
        assert_eq!(owner.ticket_census_for_test().0, 2);
        let arena = call(&mut owner, 4, n, 0, 0).unwrap();
        let wi = call(&mut owner, 1, query, 1, 0).unwrap();
        let wv = call(&mut owner, 1, query, 3, 0).unwrap();
        let before = owner.owner_snapshot_for_test(arena, wi).unwrap();
        let successor = call(&mut owner, 3, arena, wi, wv).unwrap();
        let after = owner.owner_snapshot_for_test(successor, wi).unwrap();
        assert_eq!((before.0, before.1 + 1, after.2), (after.0, after.1, wv));
        let ri = call(&mut owner, 1, query, 0, 0).unwrap();
        let a = call(&mut owner, 1, task, ri, 0).unwrap();
        let b = call(&mut owner, 2, successor, wi, 0).unwrap();
        let zi = call(&mut owner, 1, query, 2, 0).unwrap();
        let c = call(&mut owner, 2, successor, zi, 0).unwrap();
        let mut host_scalar = -923;
        call(&mut owner, 7, successor, 0, 0).unwrap();
        assert_eq!(owner.first_failure(), None);
        let tickets_after = owner.ticket_census_for_test();
        assert_eq!(
            (tickets_after.0, tickets_after.1, tickets_after.2),
            (4, tickets_before.1, tickets_before.2)
        );
        assert_eq!(trace.get().attempt_count, 6); // no post-entry covered acquisition
        let done = owner.finish();
        assert_eq!(done.first_failure, None);
        assert!(!done.capture_activated);
        super::p0_s1_closed(done.store, 3);
        assert_eq!(
            done.store.initialized_bytes,
            (2 * t.len() + 2 * q.len() + n as usize) as u64 * 8
        );
        assert_eq!((t.as_ptr(), q.as_ptr()), input_identity);
        assert_eq!((t, q), (originals.0.as_slice(), originals.1.as_slice()));
        closed(&trace);
        // Host publication is deliberately after complete core disposal.
        assert_eq!(host_scalar, -923);
        host_scalar = a + 100 * b + 10_000 * c;
        assert_eq!(host_scalar, expected);
    }

    #[test]
    fn native_core_no_loop_operations_report_7337() {
        no_loop_core(&TASK, &Q, 4, EXACT, 7337);
    }
    #[test]
    fn native_core_same_operations_alternate_data_report_8911() {
        no_loop_core(&TASK, &[0, 3, 1, 89], 4, EXACT, 8911);
    }
    #[test]
    fn native_core_sixty_four_words_report_9118() {
        let task = std::array::from_fn::<_, 64, _>(|n| n as i64 % 50 + 5);
        let p = P0S1Profile {
            payload_request_bytes: 1056,
            initialization_words: 246,
            ..EXACT
        };
        no_loop_core(&task, &[63, 62, 0, 91], 64, p, 9118);
    }

    fn refusal(
        p: P0S1Profile,
        t: &[i64],
        q: &[i64],
        n: i64,
        slots: usize,
        rc: NativeS2CaptureDescriptor,
        expected: P0S2Failure,
    ) {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let (error, receipt) =
            NativePreparedS2::prepare_observed(p, [t, q], n, slots, rc, None, &trace)
                .err()
                .expect("preparation must refuse");
        assert_eq!(error, expected);
        assert!(receipt.is_none());
        assert_eq!(trace.get(), P0S2PrefixTrace::default()); // all fit checks before first site
    }

    #[test]
    fn native_core_setup_exact_and_one_short() {
        assert_eq!(NativePreparedS2::required_setup(4).unwrap(), 648);
        refusal(
            P0S1Profile {
                setup_request_bytes: 647,
                ..EXACT
            },
            &TASK,
            &Q,
            4,
            4,
            descriptor(),
            P0S1Failure::SetupBudget.into(),
        );
        native_core_no_loop_operations_report_7337();
    }
    #[test]
    fn native_core_payload_one_short_four_and_sixty_four() {
        refusal(
            P0S1Profile {
                payload_request_bytes: 95,
                ..EXACT
            },
            &TASK,
            &Q,
            4,
            4,
            descriptor(),
            P0S1Failure::PayloadBudget.into(),
        );
        let task = [7; 64];
        refusal(
            P0S1Profile {
                payload_request_bytes: 1055,
                initialization_words: 246,
                ..EXACT
            },
            &task,
            &Q,
            64,
            4,
            descriptor(),
            P0S1Failure::PayloadBudget.into(),
        );
    }
    #[test]
    fn native_core_initialization_one_short_four_and_sixty_four() {
        refusal(
            P0S1Profile {
                initialization_words: 65,
                ..EXACT
            },
            &TASK,
            &Q,
            4,
            4,
            descriptor(),
            P0S1Failure::InitializationBudget.into(),
        );
        refusal(
            P0S1Profile {
                payload_request_bytes: 1056,
                initialization_words: 245,
                ..EXACT
            },
            &[7; 64],
            &Q,
            64,
            4,
            descriptor(),
            P0S1Failure::InitializationBudget.into(),
        );
    }
    #[test]
    fn native_core_terminal_one_short_refuses_before_acquisition() {
        refusal(
            P0S1Profile {
                terminal_records: 4,
                ..EXACT
            },
            &TASK,
            &Q,
            4,
            4,
            descriptor(),
            P0S1Failure::TerminalBudget.into(),
        );
    }
    #[test]
    fn native_core_shape_descriptor_and_ticket_population_refuse_first() {
        refusal(
            P0S1Profile {
                root_records: 2,
                ..EXACT
            },
            &TASK,
            &Q,
            4,
            4,
            descriptor(),
            P0S2Failure::PreparedShape,
        );
        refusal(
            EXACT,
            &TASK,
            &Q,
            4,
            3,
            descriptor(),
            P0S2Failure::PreparedShape,
        );
        for rc in [
            descriptor().invalid_shape_for_test(16,8,true),
            descriptor().invalid_shape_for_test(8,1,true),
            descriptor().invalid_shape_for_test(8,8,false),
        ] {
            refusal(EXACT, &TASK, &Q, 4, 4, rc, P0S2Failure::PreparedShape);
        }
    }
    #[test]
    fn native_core_signed_length_and_layout_overflow_refuse_first() {
        refusal(
            EXACT,
            &TASK,
            &Q,
            -1,
            4,
            descriptor(),
            P0S1Failure::InvalidLength.into(),
        );
        refusal(
            EXACT,
            &TASK,
            &Q,
            i64::MAX,
            4,
            descriptor(),
            P0S1Failure::RequestOverflow.into(),
        );
        assert_eq!(
            NativePreparedS2::required_setup(usize::MAX).unwrap_err(),
            P0S2Failure::from(P0S1Failure::RequestOverflow)
        );
    }

    #[test]
    fn native_core_twelve_preparation_fault_cuts_release_original_prefix() {
        let sizes = [128, 40, 96, 32, 32, 32];
        let mut cases = 0;
        for (position, site) in SITES.into_iter().enumerate() {
            for after in [false, true] {
                let trace = Cell::new(P0S2PrefixTrace::default());
                let (error, receipt) = NativePreparedS2::prepare_observed(
                    EXACT,
                    [&TASK, &Q],
                    4,
                    4,
                    descriptor(),
                    Some((site, after)),
                    &trace,
                )
                .err()
                .unwrap();
                assert_eq!(error, P0S2Failure::from(P0S1Failure::Allocation));
                let observed = trace.get();
                let acquired = position + usize::from(after);
                assert_eq!(usize::from(observed.attempt_count), position + 1);
                assert_eq!(usize::from(observed.acquisition_count), acquired);
                for (i, s) in SITES.into_iter().enumerate() {
                    let record = observed.records[s as usize];
                    if i <= position {
                        assert_eq!((record.requested_bytes, record.alignment), (sizes[i], 8));
                        assert_eq!(usize::from(record.attempt_ordinal), i + 1);
                    } else {
                        assert_eq!(record, Default::default());
                    }
                    assert_eq!(record.acquired, u8::from(i < acquired));
                    if i < acquired {
                        assert_eq!(usize::from(record.acquisition_ordinal), i + 1);
                    }
                }
                if let Some(r) = receipt {
                    super::p0_s1_closed(r, 0);
                    assert_eq!(r.initialized_bytes, 0);
                }
                closed(&trace);
                cases += 1;
                eprintln!("S2b-R0 preparation site={site} after={after} assertions=complete");
            }
        }
        assert_eq!(cases, 12);
        eprintln!("S2b-R0 preparation complete_cases={cases}");
    }
    #[test]
    fn native_core_empty_payloads_have_no_raw_acquisition_and_refuse_index() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let p = P0S1Profile {
            payload_request_bytes: 0,
            initialization_words: 46,
            ..EXACT
        };
        let mut owner = prepared(p, &[], &[], 0, &trace);
        assert_eq!(
            (trace.get().attempt_count, trace.get().acquisition_count),
            (3, 3)
        );
        let arena = call(&mut owner, 4, 0, 0, 0).unwrap();
        assert_eq!(
            call(&mut owner, 2, arena, 0, 0),
            Err(P0S2Failure::Index.status())
        );
        let done = owner.finish();
        assert_eq!(done.first_failure, Some(P0S2Failure::Index));
        super::p0_s1_closed(done.store, 3);
        assert_eq!(
            (done.store.backing_allocations, done.store.initialized_bytes),
            (0, 0)
        );
        closed(&trace);
    }

    #[test]
    fn native_core_late_index_preserves_first_status_and_failure_scratch() {
        for op in [1, 2, 3] {
            for bad in [-1, 4] {
                let trace = Cell::new(P0S2PrefixTrace::default());
                let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
                let task = call(&mut owner, 0, 0, 0, 0).unwrap();
                let arena = call(&mut owner, 4, 4, 0, 0).unwrap();
                // The one WRITE in the retained shape has its secured fourth
                // ticket. A late read follows that WRITE; a bad WRITE follows
                // arena activation and must fail before its commit.
                let successor = if op == 3 {
                    arena
                } else {
                    call(&mut owner, 3, arena, 1, 73).unwrap()
                };
                let first = owner.owner_snapshot_for_test(successor, 1).unwrap();
                let word = if op == 1 { task } else { successor };
                assert_eq!(
                    call(&mut owner, op, word, bad, 89),
                    Err(P0S2Failure::Index.status())
                );
                assert_eq!(owner.first_failure(), Some(P0S2Failure::Index));
                assert_eq!(
                    call(&mut owner, 99, 0, 0, 0),
                    Err(P0S2Failure::Index.status())
                );
                assert_eq!(owner.owner_snapshot_for_test(successor, 1).unwrap(), first);
                let done = owner.finish();
                assert_eq!(done.first_failure, Some(P0S2Failure::Index));
                super::p0_s1_closed(done.store, 3);
                assert_eq!(done.store.initialized_bytes, 160);
                closed(&trace);
            }
        }
    }
    #[test]
    fn native_core_ticket_capacity_is_checked_before_write_commit() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
        let arena = call(&mut owner, 4, 4, 0, 0).unwrap();
        let next = call(&mut owner, 3, arena, 1, 73).unwrap();
        let before = owner.owner_snapshot_for_test(next, 1).unwrap();
        let tickets = owner.ticket_census_for_test();
        assert_eq!(
            call(&mut owner, 3, next, 1, 89),
            Err(P0S2Failure::PreparedPopulation.status())
        );
        assert_eq!(owner.first_failure(), Some(P0S2Failure::PreparedPopulation));
        assert_eq!(owner.owner_snapshot_for_test(next, 1).unwrap(), before);
        assert_eq!(owner.ticket_census_for_test(), tickets);
        assert_eq!(trace.get().attempt_count, 6);
        let done = owner.finish();
        super::p0_s1_closed(done.store, 3);
        closed(&trace);
    }
    #[test]
    fn native_core_write_and_transfer_retire_old_ticket() {
        for op in [3, 6] {
            let trace = Cell::new(P0S2PrefixTrace::default());
            let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
            let old = call(&mut owner, 4, 4, 0, 0).unwrap();
            let new = call(&mut owner, op, old, 1, 73).unwrap();
            assert_ne!(old, new);
            assert_eq!(call(&mut owner, 5, new, 0, 0), Ok(4));
            assert_eq!(
                call(&mut owner, 5, old, 0, 0),
                Err(P0S2Failure::StaleOwner.status())
            );
            assert_eq!(owner.first_failure(), Some(P0S2Failure::StaleOwner));
            let done = owner.finish();
            super::p0_s1_closed(done.store, 3);
            closed(&trace);
        }
    }
    #[test]
    fn native_core_immutable_task_rejects_write_and_drop() {
        for op in [3, 7] {
            let trace = Cell::new(P0S2PrefixTrace::default());
            let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
            let task = call(&mut owner, 0, 0, 0, 0).unwrap();
            assert_eq!(
                call(&mut owner, op, task, 0, 73),
                Err(P0S2Failure::WrongMode.status())
            );
            assert_eq!(owner.first_failure(), Some(P0S2Failure::WrongMode));
            let done = owner.finish();
            super::p0_s1_closed(done.store, 2);
            closed(&trace);
        }
        assert_eq!(TASK, [11, 23, 37, 41]);
    }
    #[test]
    fn native_core_invalid_words_do_not_dereference_caller_addresses() {
        for word in [0, 1, -1, i64::MAX] {
            let trace = Cell::new(P0S2PrefixTrace::default());
            let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
            assert_eq!(
                call(&mut owner, 1, word, 0, 0),
                Err(P0S2Failure::ForeignRoot.status())
            );
            assert_eq!(owner.first_failure(), Some(P0S2Failure::ForeignRoot));
            let done = owner.finish();
            super::p0_s1_closed(done.store, 2);
            closed(&trace);
        }
    }
    #[test]
    fn native_core_foreign_simultaneously_live_preparation_refuses() {
        let trace_a = Cell::new(P0S2PrefixTrace::default());
        let trace_b = Cell::new(P0S2PrefixTrace::default());
        let mut a = prepared(EXACT, &TASK, &Q, 4, &trace_a);
        let mut b = prepared(EXACT, &TASK, &Q, 4, &trace_b);
        let foreign = call(&mut a, 0, 0, 0, 0).unwrap();
        assert_eq!(
            call(&mut b, 1, foreign, 0, 0),
            Err(P0S2Failure::ForeignRoot.status())
        );
        assert_eq!(a.first_failure(), None);
        assert_eq!(b.first_failure(), Some(P0S2Failure::ForeignRoot));
        assert_eq!(call(&mut a, 1, foreign, 2, 0), Ok(37));
        let done_a = a.finish();
        let done_b = b.finish();
        super::p0_s1_closed(done_a.store, 2);
        super::p0_s1_closed(done_b.store, 2);
        closed(&trace_a);
        closed(&trace_b);
        // No cross-disposal/address-reuse guarantee is inferred from this control.
    }
    #[test]
    fn native_core_null_result_fixes_status_before_any_later_operation() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
        let expected = P0S2Failure::from(P0S1Failure::InvalidOwner);
        let status = unsafe {
            native_s2_call(
                std::ptr::from_mut(&mut owner).cast(),
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
            )
        };
        assert_eq!(status, expected.status());
        assert_eq!(owner.first_failure(), Some(expected));
        assert_eq!(call(&mut owner, 0, 0, 0, 0), Err(expected.status()));
        let done = owner.finish();
        super::p0_s1_closed(done.store, 2);
        closed(&trace);
    }
    #[test]
    fn native_core_finish_marks_undischarged_owner_and_releases_it() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
        call(&mut owner, 4, 4, 0, 0).unwrap();
        let done = owner.finish();
        assert_eq!(done.first_failure, Some(P0S2Failure::UndischargedOwner));
        assert!(!done.capture_activated);
        super::p0_s1_closed(done.store, 3);
        closed(&trace);
    }
    #[test]
    fn native_core_every_operation_prefix_drop_closes_physical_backing() {
        // Twelve helper calls of the no-loop shape. Cut0 follows preparation;
        // cut12 follows the arena's explicit logical Drop. No generated edge claim.
        let mut cases = 0;
        for cut in 0..=12 {
            let trace = Cell::new(P0S2PrefixTrace::default());
            let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
            let mut task = 0;
            let mut query = 0;
            let mut arena = 0;
            let mut wi = 0;
            let mut wv = 0;
            let mut ri = 0;
            let mut zi = 0;
            for step in 0..cut {
                match step {
                    0 => task = call(&mut owner, 0, 0, 0, 0).unwrap(),
                    1 => query = call(&mut owner, 0, 1, 0, 0).unwrap(),
                    2 => arena = call(&mut owner, 4, 4, 0, 0).unwrap(),
                    3 => wi = call(&mut owner, 1, query, 1, 0).unwrap(),
                    4 => wv = call(&mut owner, 1, query, 3, 0).unwrap(),
                    5 => arena = call(&mut owner, 3, arena, wi, wv).unwrap(),
                    6 => ri = call(&mut owner, 1, query, 0, 0).unwrap(),
                    7 => {
                        call(&mut owner, 1, task, ri, 0).unwrap();
                    }
                    8 => {
                        call(&mut owner, 2, arena, wi, 0).unwrap();
                    }
                    9 => zi = call(&mut owner, 1, query, 2, 0).unwrap(),
                    10 => {
                        call(&mut owner, 2, arena, zi, 0).unwrap();
                    }
                    11 => {
                        call(&mut owner, 7, arena, 0, 0).unwrap();
                    }
                    _ => unreachable!(),
                }
            }
            assert_eq!(owner.first_failure(), None);
            drop(owner); // physical guard, including unused arena before activation
            assert_eq!(trace.get().attempt_count, 6);
            closed(&trace);
            cases += 1;
            eprintln!("S2b-R0 helper prefix cut={cut} assertions=complete");
        }
        assert_eq!(cases, 13);
        eprintln!("S2b-R0 helper prefix complete_cases={cases}");
    }
    #[test]
    fn native_core_unobserved_preparation_and_disposal_use_same_store() {
        let mut owner = NativePreparedS2::prepare(EXACT, [&TASK, &Q], 4, 4, descriptor())
            .unwrap_or_else(|(e, _)| panic!("unobserved core preparation: {e}"));
        let task = call(&mut owner, 0, 0, 0, 0).unwrap();
        assert_eq!(call(&mut owner, 1, task, 2, 0), Ok(37));
        let done = owner.finish();
        assert_eq!(done.first_failure, None);
        assert!(!done.capture_activated);
        super::p0_s1_closed(done.store, 2);
    }
    #[test]
    fn native_source_r1_no_loop_lowers_emits_and_holds_invocation() {
        let (artifact,entry)=super::p0_s1_native(super::p0_s1_source_module(NO_LOOP));
        let plan=artifact.native_s2_plan_for_test(entry).expect("retained native S2 plan");
        assert_eq!((plan.entry,plan.arena_logical_parameter,plan.arena_host_argument),(entry,1,0));
        assert!(plan.ticket_slots>=4);
        assert!(!plan.operation_sites.is_empty());
        let before=artifact.runtime_state();
        let mut output=[NativeScalar::I64(-923)];
        let error=artifact.invoke_into_with_p0_s1_profile(entry,&[NativeScalar::I64(4)],&mut output,EXACT)
            .err().expect("real invocation context/capture remains unavailable");
        assert!(error.to_string().contains("native S2 complete source/caller/provider/U_N admission is not installed"));
        assert_eq!(output,[NativeScalar::I64(-923)]);
        assert_eq!(artifact.runtime_state(),before);
    }
    #[test]
    fn native_core_task_snapshot_survives_later_host_mutation() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let mut task = TASK;
        let mut query = Q;
        let identities = (task.as_ptr(), query.as_ptr());
        let mut owner = prepared(EXACT, &task, &query, 4, &trace);
        task[2] = 99;
        query[3] = 17;
        let t = call(&mut owner, 0, 0, 0, 0).unwrap();
        let q = call(&mut owner, 0, 1, 0, 0).unwrap();
        assert_eq!(call(&mut owner, 1, t, 2, 0), Ok(37));
        assert_eq!(call(&mut owner, 1, q, 3, 0), Ok(73));
        assert_eq!((task.as_ptr(), query.as_ptr()), identities);
        assert_eq!((task[2], query[3]), (99, 17));
        let done = owner.finish();
        assert_eq!(done.first_failure, None);
        super::p0_s1_closed(done.store, 2);
        closed(&trace);
    }
    #[test]
    fn native_core_invalid_import_and_opcode_fix_the_first_cause() {
        for (op, input, expected) in [
            (0, -1, P0S2Failure::Index),
            (0, 2, P0S2Failure::Index),
            (99, 0, P0S1Failure::InvalidOwner.into()),
        ] {
            let trace = Cell::new(P0S2PrefixTrace::default());
            let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
            assert_eq!(call(&mut owner, op, input, 0, 0), Err(expected.status()));
            assert_eq!(owner.first_failure(), Some(expected));
            assert_eq!(call(&mut owner, 0, 0, 0, 0), Err(expected.status()));
            assert_eq!(owner.ticket_census_for_test().0, 2);
            let done = owner.finish();
            assert_eq!(done.first_failure, Some(expected));
            super::p0_s1_closed(done.store, 2);
            closed(&trace);
        }
    }
    #[test]
    fn native_core_saved_arena_length_refuses_before_activation() {
        let trace = Cell::new(P0S2PrefixTrace::default());
        let mut owner = prepared(EXACT, &TASK, &Q, 4, &trace);
        assert_eq!(
            call(&mut owner, 4, 3, 0, 0),
            Err(P0S2Failure::PreparedShape.status())
        );
        assert_eq!(owner.first_failure(), Some(P0S2Failure::PreparedShape));
        assert_eq!(owner.ticket_census_for_test().0, 2);
        let done = owner.finish();
        assert_eq!(done.first_failure, Some(P0S2Failure::PreparedShape));
        super::p0_s1_closed(done.store, 2);
        assert_eq!(done.store.initialized_bytes, 128);
        assert_eq!(
            (
                done.store.backing_allocations,
                done.store.backing_deallocations
            ),
            (3, 3)
        );
        assert_eq!(trace.get().attempt_count, 6);
        closed(&trace);
    }
    fn native_r1_legal(source:&str) -> Loom::lir::backend_legal::BackendLegalLirModule {
        let module=super::p0_s1_source_module(source);let target=module.selected_target.clone();
        let validated=OwnershipValidatedLirModule::validate(module).unwrap();
        Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(validated,&target).unwrap()
    }
    #[test]
    fn native_r1_actual_lowering_binds_all_four_store_operations() {
        let module=native_r1_legal(NO_LOOP);
        let plans=module.native_s2_plans().unwrap();assert_eq!(plans.len(),1);
        let plan=&plans[0];assert_eq!(plan.arena_host_argument,0);
        let descriptor=module.descriptors[plan.descriptor];
        assert_eq!((descriptor.payload_size,descriptor.payload_alignment),(8,8));
        for expected in [Loom::lir::types::P0S2Operation::Import,Loom::lir::types::P0S2Operation::ReadTask,
            Loom::lir::types::P0S2Operation::Read,Loom::lir::types::P0S2Operation::Write] {
            assert!(plan.operation_sites.iter().any(|(function,instruction)| matches!(
                module.functions[*function].instructions[*instruction].operation,
                BackendInstruction::P0S2 { operation,.. } if operation==expected)));
        }
        native_jit::validate(&module).unwrap();
    }
    // X1 round 2 P-B preserves S2b's existing straight-line source route.
    // It grants no native loop, W2 projection or source invocation admission.
    #[test]
    fn native_x1_r2_import_uses_the_distinct_borrowable_p0_entry() {
        use Loom::lir::module::OwnershipClass;
        let module = native_r1_legal(NO_LOOP);
        let plans = module.native_s2_plans().unwrap();
        assert_eq!(plans.len(), 1);
        let mut imports = 0;
        let mut writes = 0;
        for &(function, instruction) in &plans[0].operation_sites {
            let data = &module.functions[function].instructions[instruction];
            match &data.operation {
                BackendInstruction::P0S2 { operation: Loom::lir::types::P0S2Operation::Import, .. } => {
                    let result = &module.functions[function].values[data.results[0]];
                    let representation = &module.representations[result.representation];
                    assert!(representation.kind.is_p0_i64_sequence());
                    assert_eq!(representation.ownership, OwnershipClass::BorrowableReference);
                    assert!(matches!(result.ownership, Loom::lir::function::ValueOwnership::Borrowed { .. }));
                    imports += 1;
                }
                BackendInstruction::P0S2 { operation: Loom::lir::types::P0S2Operation::Write, operands } => {
                    let result = &module.functions[function].values[data.results[0]];
                    let operand = &module.functions[function].values[operands[0]];
                    assert_eq!(module.representations[result.representation].ownership, OwnershipClass::Managed);
                    assert_eq!(result.representation, operand.representation);
                    writes += 1;
                }
                _ => {}
            }
        }
        // Six textual imports: two in the initializer body and four in the
        // generated let helper. Distinct source occurrences are all retained.
        assert_eq!((imports, writes), (6, 1));
        native_jit::validate(&module).unwrap();
    }
    #[test]
    fn native_r1_write_failure_binding_keeps_precommit_owner() {
        let module=native_r1_legal(NO_LOOP);let plans=module.native_s2_plans().unwrap();
        let mut writes=0;
        for &(function,instruction) in &plans[0].operation_sites {
            if let BackendInstruction::P0S2 { operation:Loom::lir::types::P0S2Operation::Write,ref operands }
                =module.functions[function].instructions[instruction].operation {
                let cleanup=module.functions[function].provenance_dataflow.instruction_cleanup[instruction]
                    .as_ref().expect("WRITE retains failure cleanup before commit");
                assert!(cleanup.operands.contains(&operands[0]));writes+=1;
            }
        }
        assert_eq!(writes,1);
    }
    #[test]
    fn native_r1_changed_backend_opcode_refuses_exact_source_replay() {
        let mut module=native_r1_legal(NO_LOOP);let mut changed=false;
        for function in module.functions.values_mut() {
            for instruction in function.instructions.values_mut() {
                if let BackendInstruction::P0S2 { ref mut operation,.. }=instruction.operation {
                    *operation=if *operation==Loom::lir::types::P0S2Operation::Import {
                        Loom::lir::types::P0S2Operation::Write
                    } else { Loom::lir::types::P0S2Operation::Import };
                    changed=true;break;
                }
            }
            if changed { break; }
        }
        assert!(changed);assert!(native_jit::validate(&module).is_err());
    }
    #[test]
    fn native_r1_changed_capture_descriptor_refuses_before_emission() {
        let mut module=native_r1_legal(NO_LOOP);let plan=module.native_s2_plans().unwrap().remove(0);
        module.descriptors[plan.descriptor].payload_size+=8;
        assert!(native_jit::validate(&module).is_err());
    }
    #[test]
    fn native_r1_nonparameter_arena_extent_refuses_native_plan() {
        let source=NO_LOOP.replace("p0_zero{n}","p0_zero{add{n,0}}");
        let module=native_r1_legal(&source);
        let error=module.native_s2_plans().unwrap_err();
        assert!(error.to_string().contains("extent is not an exact entry parameter"));
    }
    #[test]
    fn native_r1_unprepared_adapter_returns_refusal_without_writing_result() {
        let mut output=-923;
        let status=unsafe { native_jit::p0_s2_context_call(std::ptr::null_mut(),0,0,0,0,&mut output) };
        assert_eq!(status,P0S1Failure::RuntimeIdentity.status());assert_eq!(output,-923);
    }

    #[test]
    fn native_r1_actual_context_cleanup_remains_available_after_fixed_error() {
        let (status,done)=native_jit::native_s2_context_cleanup_for_test(EXACT);
        assert_eq!(status,P0S2Failure::Index.status());
        assert_eq!(done.first_failure,Some(P0S2Failure::Index));
        assert!(!done.capture_activated);super::p0_s1_closed(done.store,3);
    }

}

#[cfg(target_pointer_width="64")]
mod s2b_source {
    use super::*;
    use Loom::codegen::native_jit::{NativePreparedS2,NativeS2CaptureDescriptor,native_s2_call,
        prepared_rc_activation_for_test};
    use Loom::lir::ids::ClosureLayoutId;
    use Loom::lir::interpreter::P0S2PrefixTrace;
    use Loom::lir::types::{P0S1Failure, P0S1Profile};
    use Loom::lir::types::p0_s2::P0S2Failure;
    use std::cell::Cell;
    const COMPONENT:P0S1Profile=P0S1Profile {root_records:3,setup_request_bytes:648,
        payload_request_bytes:96,initialization_words:66,terminal_records:5};
    fn source_module() -> Loom::lir::backend_legal::BackendLegalLirModule {
        let source=super::p0_s1_source_module(super::s2b_r0::NO_LOOP);
        let target=source.selected_target.clone();
        Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            OwnershipValidatedLirModule::validate(source).unwrap(),&target).unwrap()
    }
    #[test]
    fn prepared_rc_activation_and_real_drop() {
        let module=source_module();let entry=module.native_s2_plans().unwrap()[0].entry;
        // Actual source descriptor + real runtime constructor/drop, not B01 success.
        for mode in [0,1,2,4] {prepared_rc_activation_for_test(&module,entry,COMPONENT,mode);}
    }
    #[test]
    fn write_and_transfer_slot_exhaustion_preserve_predecessor() {
        for operation in [3,6] {
            let trace=Cell::new(P0S2PrefixTrace::default());
            let descriptor=NativeS2CaptureDescriptor::scalar(ClosureLayoutId::from_u32(0));
            let mut owner=NativePreparedS2::prepare_observed(COMPONENT,
                [&[11,23,37,41],&[2,1,0,73]],4,4,descriptor,None,&trace)
                .unwrap_or_else(|(e,_)|panic!("slot-control preparation: {e}"));
            let mut output=-923;
            assert_eq!(unsafe {native_s2_call(std::ptr::from_mut(&mut owner).cast(),4,4,0,0,&mut output)},0);
            let arena=output;
            assert_eq!(unsafe {native_s2_call(std::ptr::from_mut(&mut owner).cast(),3,arena,1,73,&mut output)},0);
            let current=output;
            let before=owner.owner_snapshot_for_test(current,1).unwrap();
            let tickets=owner.ticket_census_for_test();assert_eq!(tickets.0,4);
            output=-923;
            // No closure retains scratch while it is inspected or reset.
            let status=unsafe {native_s2_call(std::ptr::from_mut(&mut owner).cast(),
                operation,current,1,89,&mut output)};
            assert_eq!(status,P0S2Failure::PreparedPopulation.status());assert_eq!(output,-923);
            assert_eq!(owner.owner_snapshot_for_test(current,1).unwrap(),before);
            assert_eq!(owner.ticket_census_for_test(),tickets);
            assert_eq!(owner.first_failure(),Some(P0S2Failure::PreparedPopulation));
            owner.release_for_required_cleanup(current).unwrap();
            let done=owner.finish();assert_eq!(done.first_failure,Some(P0S2Failure::PreparedPopulation));
            super::p0_s1_closed(done.store,3);
            let observed=trace.get();assert_eq!(observed.attempt_count,6);
            for record in &observed.records {assert_eq!(record.acquired,record.released);}
        }
    }
    #[test]
    fn prepared_capture_metadata_refusal_and_provider_cut() {
        let module=source_module();let plan=module.native_s2_plans().unwrap().remove(0);
        // Missing secured runtime metadata refuses before capture activation.
        prepared_rc_activation_for_test(&module,plan.entry,COMPONENT,3);
        // Local constructor and real drop preserve presecured map/event capacities.
        prepared_rc_activation_for_test(&module,plan.entry,COMPONENT,0);
        // The raw-capture provider is actually in reach during core preparation.
        // Before/after cuts exercise its Allocation result and original-grant
        // discharge. This does not qualify whole generated-source providers or
        // the separate context/state Box global allocator.
        for after in [false,true] {
            let trace=Cell::new(P0S2PrefixTrace::default());
            let (error,receipt)=NativePreparedS2::prepare_observed(COMPONENT,
                [&[11,23,37,41],&[2,1,0,73]],4,4,
                NativeS2CaptureDescriptor::scalar(plan.capture_layout),Some((1,after)),&trace)
                .err().unwrap();
            assert_eq!(error,P0S2Failure::from(P0S1Failure::Allocation));
            assert!(receipt.is_none());
            let observed=trace.get();let capture=observed.records[1];
            assert_eq!((observed.attempt_count,observed.acquisition_count),(2,1+u8::from(after)));
            assert_eq!((capture.requested_bytes,capture.alignment),(40,8));
            assert_eq!((capture.acquired,capture.released),(u8::from(after),u8::from(after)));
            for record in observed.records {
                assert_eq!(record.acquired,record.released);
                if record.acquired==1 {
                    assert_ne!(record.identity,0);
                    assert_eq!(record.identity,record.release_identity);
                    assert!(record.request_known);
                }
            }
        }
    }
}


/// Native W1 and L1 R0/R1 author controls. Every control is NOT RUN by this author.
/// L1 compilation uses the committed phi/edge producer and native emitter;
/// public loop execution remains refused until the prepared entrance is wired.
#[cfg(target_pointer_width = "64")]
mod native_l1_r0 {
    use super::*;
    const HELD: &str = "native L1 prepared entrance/caller/provider/terminal correspondence is not installed";
    const DEPTH_TWO: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{{{n,{7,9}},b},0},p0_drop{b}},0}}}";
    const DEPTH_THREE: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{p0_field{{{n,{7,{9,11}}},b},0},1},p0_drop{b}},0}}}";
    const BOTH: &str = "fn{main,{n},let{b,p0_zero{n},p0_field{{p0_field{p0_field{{{1,{2,3}},{4,{5,6}}},1},1},p0_drop{b}},0}}}";
    // R1: each header carries exactly one exclusive arena; each exit
    // returns that same owner for main to drop once. Fuel is ordinary data.
    const COUNT: &str = concat!(
        "fn{main,{n},let{e,count{{{n,0},p0_zero{n}}},p0_field{{p0_field{e,1},p0_drop{p0_take{e,0}}},0}}}\n",
        "fn{count,{f},if{eq{p0_field{p0_field{f,0},0},0},",
        "{p0_take{f,1},p0_field{p0_field{f,0},1}},",
        "count{{{sub{p0_field{p0_field{f,0},0},1},add{p0_field{p0_field{f,0},1},1}},p0_take{f,1}}}}}"
    );
    const WALK: &str = concat!(
        "fn{main,{n},let{e,walk{{{{n,0},{0,1}},p0_zero{n}}},p0_field{{p0_field{e,1},p0_drop{p0_take{e,0}}},0}}}\n",
        "fn{walk,{f},if{eq{p0_field{p0_field{p0_field{f,0},0},0},0},",
        "{p0_take{f,1},p0_field{p0_field{p0_field{f,0},1},0}},",
        "walk{{{{sub{p0_field{p0_field{p0_field{f,0},0},0},1},p0_field{p0_field{p0_field{f,0},0},1}},",
        "{add{p0_field{p0_field{p0_field{f,0},1},0},p0_field{p0_field{p0_field{f,0},1},1}},",
        "p0_field{p0_field{p0_field{f,0},1},1}}},p0_take{f,1}}}}}"
    );
    const FIND: &str = concat!(
        "fn{main,{n},let{e,find{{{n,0},p0_zero{n}}},p0_field{{p0_field{e,1},p0_drop{p0_take{e,0}}},0}}}\n",
        "fn{find,{f},if{eq{p0_field{p0_field{f,0},0},0},{p0_take{f,1},0},",
        "if{eq{p0_field{p0_field{f,0},0},p0_field{p0_field{f,0},1}},{p0_take{f,1},1},",
        "find{{{sub{p0_field{p0_field{f,0},0},1},add{p0_field{p0_field{f,0},1},1}},p0_take{f,1}}}}}}"
    );
    // The former inadmissible COUNT: an admitted S-1 scalar loop since contract
    // section 2.2a, kept as the native HELD subject.
    const SCALAR_ONLY_COUNT: &str = concat!(
        "fn{main,{n},p0_field{{count{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
        "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
        "count{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}"
    );
    // S-1: Claude D 0051's store-free M2 triple text, byte for byte.
    const M2_TRIPLE: &str = concat!(
        "fn{m2_fn0,{m2_arg0},m2_loop0{{{m2_arg0,0},0}}}\n",
        "fn{m2_loop0,{f},if{eq{p0_field{p0_field{f,0},0},0},p0_field{f,1},",
        "m2_loop0{{{sub{p0_field{p0_field{f,0},0},1},add{p0_field{p0_field{f,0},1},1}},",
        "add{add{add{p0_field{f,1},1},1},1}}}}}\n"
    );
    const COMB: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_F2.loom");
    const COMB_QL: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_F2QL.loom");

    fn legal(source: &str) -> Loom::lir::backend_legal::BackendLegalLirModule {
        let module = p0_s1_source_module(source);
        let target = module.selected_target.clone();
        Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(), &target,
        ).unwrap()
    }
    fn run_w1(source: &str, n: i64, expected: &[i64]) {
        let module = p0_s1_source_module(source);
        let profile = Loom::lir::types::P0S1Profile::single(n).unwrap();
        let (mut interpreter, entry, environment) = p0_s1_interpreter(&module,
            Loom::lir::interpreter::InterpreterLimits::default()).unwrap();
        let interpreted = interpreter.execute_with_p0_s1_profile(entry,
            &[environment, RuntimeValue::I64(n)],
            p0_s1_interpreter_profile(&interpreter, entry, profile)).unwrap();
        assert_eq!(interpreted.iter().map(|v|v.as_i64().unwrap()).collect::<Vec<_>>(), expected);
        p0_s1_closed(interpreter.p0_s1_receipt().unwrap(), 1);
        let (artifact, entry) = p0_s1_native(module);
        // Diagnostic funding for functional oracles only. No independent
        // numeric fit/capacity oracle is claimed by these W1 controls.
        let (setup, initialization, terminal) = artifact.p0_s1_native_request_for_test(entry, 1).unwrap();
        let mut output = vec![NativeScalar::I64(-923); expected.len()];
        let (outcome, receipt) = artifact.invoke_into_with_p0_s1_profile(entry,
            &[NativeScalar::I64(n)], &mut output, Loom::lir::types::P0S1Profile {
                setup_request_bytes: setup,
                initialization_words: profile.initialization_words.checked_add(initialization).unwrap(),
                terminal_records: terminal, ..profile
            }).unwrap();
        assert!(matches!(outcome, ExecutionOutcome::Returned(_)));
        assert_eq!(output, expected.iter().map(|n|NativeScalar::I64(*n)).collect::<Vec<_>>());
        p0_s1_closed(receipt, 1);
    }
    #[test]
    fn native_w1_depth_two_whole_field_executes() {
        for n in [0, 5] { run_w1(DEPTH_TWO, n, &[n, 7, 9]); }
    }
    #[test]
    fn native_w1_depth_three_subfield_executes() {
        for n in [0, 4] { run_w1(DEPTH_THREE, n, &[7, 9, 11]); }
    }
    #[test]
    fn native_w1_both_number_fields_execute() {
        for n in [0, 3] { run_w1(BOTH, n, &[5, 6]); }
    }
    #[test]
    fn native_w1_nested_number_helper_argument_executes() {
        const SOURCE: &str = concat!(
            "fn{main,{n},let{b,p0_zero{n},p0_field{{pick{{n,{7,9}}},p0_drop{b}},0}}}\n",
            "fn{pick,{x},p0_field{x,1}}"
        );
        for n in [0, 5] { run_w1(SOURCE, n, &[7, 9]); }
    }
    fn nested_projection(module: &Loom::lir::backend_legal::BackendLegalLirModule)
        -> (Loom::lir::ids::LirFunctionId, Loom::lir::ids::BackendInstId,
            Loom::compiler::lowering_plan::RepresentationId) {
        module.functions.iter().find_map(|(function, body)|
            body.instructions.iter().find_map(|(instruction, data)| {
                if let BackendInstruction::P0Project { schema, field:0, values, .. } = &data.operation {
                    if values.len() == 3 { return Some((function, instruction, *schema)); }
                }
                None
            })).expect("reached three-leaf whole-field projection")
    }
    #[test]
    fn native_w1_managed_leaf_refuses_at_actual_backend_gate() {
        let mut module = legal(DEPTH_TWO);
        let (function, instruction, schema) = nested_projection(&module);
        let sequence = module.representations.iter().find(|(_, r)|r.kind.is_p0_i64_sequence())
            .map(|(id, _)|id).unwrap();
        let child = module.representations[schema].aggregate.as_ref().unwrap().fields[0];
        module.representations[child].aggregate.as_mut().unwrap().fields[1] = sequence;
        let error = Loom::lir::backend_legal::validate_p0_backend_instruction(&module,
            &module.functions[function], &module.functions[function].instructions[instruction]).unwrap_err();
        assert!(error.to_string().contains("P0-S1 admits only a scalar pair as a multi-register field"));
    }
    #[test]
    fn native_w1_partial_number_field_refuses_at_actual_backend_gate() {
        let module = legal(DEPTH_TWO);
        let (function, instruction, _) = nested_projection(&module);
        let mut changed = module.functions[function].instructions[instruction].clone();
        let BackendInstruction::P0Project { values, .. } = &mut changed.operation else { unreachable!() };
        values.pop(); changed.results.pop();
        let error = Loom::lir::backend_legal::validate_p0_backend_instruction(&module,
            &module.functions[function], &changed).unwrap_err();
        assert!(error.to_string().contains("P0-S1 backend selection is not the complete logical field"));
    }
    #[test]
    fn native_w1_task_tuple_refuses_at_native_storage_boundary() {
        let source = "fn{main,{n},p0_field{{p0_field{{{p0_import{0},1},2},1},p0_drop{p0_zero{n}}},0}}";
        let file = P0S1SourceFile::new(source);
        let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime().unwrap();
        let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["codex".into(), "native-w1-negative".into()],vec!["main".into()],vec![]).unwrap();
        // Committed logical W2 admits this task-loan field. Native W2 stays
        // held: require the actual storage boundary's refusal, before a native
        // artifact can be compiled or invoked.
        let module = Linker::new().link_p0_s1_executable_lir_for_target(file.path(),context,target.clone(),
            Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states:4096,steps:100_000 }).expect("committed W2 task tuple must link");
        let validated = OwnershipValidatedLirModule::validate(module)
            .expect("committed W2 task tuple must pass logical ownership validation");
        let error = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(validated, &target)
            .err().expect("native W2 task tuple must refuse before native compilation");
        assert!(matches!(&error, Loom::compiler::storage_legalizer::LegalizationError::Validation(_)));
        assert_eq!(error.to_string(), "P0-S1 admits only a scalar pair as a multi-register field");
    }

    // S-1 (contract section 2.2a): the scalar-only COUNT now links privately as
    // an admitted scalar loop. Native stays HELD: compilation refuses before any
    // artifact exists. Renamed from
    // `native_l1_scalar_only_frame_still_refuses_before_native_compilation`.
    #[test]
    fn native_l1_s1_scalar_only_count_is_held() {
        assert_native_s1_held(SCALAR_ONLY_COUNT, "main");
    }

    // S-1: the store-free M2 shape is HELD on native too.
    #[test]
    fn native_l1_s1_store_free_scalar_loop_is_held() {
        assert_native_s1_held(M2_TRIPLE, "m2_fn0");
    }

    fn assert_native_s1_held(source: &str, root: &str) {
        let file = P0S1SourceFile::new(source);
        let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime().unwrap();
        let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["codex".into(), "native-l1-scalar-negative".into()], vec![root.into()], vec![]).unwrap();
        let module = Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context, target.clone(),
            Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states:16_384, steps:1_048_576 }).expect("an S-1 scalar loop links privately");
        let legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(), &target).unwrap();
        let error = match native_jit::compile(legal) {
            Ok(_) => panic!("an S-1 scalar loop must stay HELD on native"),
            Err(error) => error,
        };
        assert!(format!("{error}").contains("native L1 HELD: S-1 scalar loop"), "{error}");
    }

    fn compile_loop(source: &str) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
        let file = P0S1SourceFile::new(source);
        let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime().unwrap();
        let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["codex".into(), "native-l1-r0".into()],vec!["main".into()],vec![]).unwrap();
        let module = Linker::new().link_p0_s1_executable_lir_for_target(file.path(),context,target.clone(),
            Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states:16_384,steps:1_048_576 }).unwrap();
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let entry = {
            let mut interpreter = Interpreter::validate(&module).unwrap();
            let root_profile = p0_s1_interpreter_profile(&interpreter, initializer,
                Loom::lir::types::P0S1Profile::single(0).unwrap());
            let values = interpreter.initialize_p0_s1_root(initializer, root_profile).unwrap();
            let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = values.as_slice()
                else { panic!("complete private source callable") };
            let entry = *entry; interpreter.release_root(environment).unwrap();
            interpreter.finish().unwrap(); entry
        };
        let legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(), &target).unwrap();
        (native_jit::compile(legal).unwrap(), entry)
    }
    fn mapped_frame(plan: &Loom::lir::backend_legal::native_l1_plan::NativeL1SourcePlan) {
        for frame in &plan.frames {
            assert!(!frame.slots.is_empty());
            assert!(!frame.edges.is_empty());
            assert_eq!(frame.slots.last().unwrap().offset_words + frame.slots.last().unwrap().words,
                frame.frame_words);
            assert_eq!(frame.edges.iter().map(|edge| edge.cells.len()).max(), Some(frame.transfer_words));
        }
    }
    fn held_entry(artifact: &native_jit::JitArtifact, entry: Loom::lir::ids::LirFunctionId, n: i64) {
        let before = artifact.runtime_state();
        let mut output = [NativeScalar::I64(-923)];
        let error = artifact.invoke_into_with_p0_s1_profile(entry, &[NativeScalar::I64(n)],
            &mut output, Loom::lir::types::P0S1Profile::single(n).unwrap()).err().unwrap();
        assert!(error.to_string().contains(HELD), "{error}");
        assert_eq!(output, [NativeScalar::I64(-923)]);
        assert_eq!(artifact.runtime_state(), before);
    }
    #[test]
    fn native_l1_countdown_cfg_compiles_and_refuses_unprepared_entry() {
        let (artifact, entry) = compile_loop(COUNT);
        let plan = artifact.native_l1_plan_for_test(entry).unwrap();
        assert!(!plan.requires_s2_helpers);
        mapped_frame(plan);
        assert_eq!(plan.frames.len(), 1);
        assert!(plan.frames[0].transfer_words >= 3);
        held_entry(&artifact, entry, 5);
    }
    #[test]
    fn native_l1_nested_frame_cfg_compiles_and_refuses_unprepared_entry() {
        let (artifact, entry) = compile_loop(WALK);
        let plan = artifact.native_l1_plan_for_test(entry).unwrap();
        assert!(!plan.requires_s2_helpers);
        mapped_frame(plan);
        assert_eq!(plan.frames.len(), 1);
        assert!(plan.frames[0].transfer_words >= 5);
        held_entry(&artifact, entry, 4);
    }
    #[test]
    fn native_l1_multiple_exit_join_compiles_and_refuses_unprepared_entry() {
        let (artifact, entry) = compile_loop(FIND);
        let plan = artifact.native_l1_plan_for_test(entry).unwrap();
        assert!(!plan.requires_s2_helpers);
        mapped_frame(plan);
        assert_eq!(plan.frames.len(), 1);
        held_entry(&artifact, entry, 4);
    }
    #[test]
    fn native_l1_demo1_f2_and_f2ql_compile_and_refuse_unprepared_entry() {
        // Meaningful R0 coverage: the two actual compiled programs. The seven
        // value/structural native cases remain a separate NOT AUTHORED catalogue,
        // because this R0 has no task-bearing prepared native entrance.
        for source in [COMB, COMB_QL] {
            let (artifact, entry) = compile_loop(source);
            let plan = artifact.native_l1_plan_for_test(entry).unwrap();
            assert!(plan.requires_s2_helpers, "comb task/store helper declaration is source-bound");
            mapped_frame(plan);
            artifact.validate_retained_authority().unwrap();
            assert_eq!(plan.frames.len(), 1);
            assert!(plan.frames[0].transfer_words >= 15);
            assert_eq!(plan.capture_sites.len(), 2);
            held_entry(&artifact, entry, 224);
        }
    }

    // R2 executes generated exports under an internal prepared test entrance.
    // All assertions below are NOT RUN by the outside author.
    mod execution_r2 {
        use super::*;
        use Loom::lir::types::P0S1Profile;
        use Loom::lir::types::p0_s2::P0S2Failure;
        const SCAN: &str = concat!(
            "fn{main,{n},report{scan{{{0,{0,p0_task_read{p0_import{1},0}}},p0_zero{n}}}}}\n",
            "fn{scan,{f},if{eq{p0_field{p0_field{f,0},0},p0_length{p0_field{f,1}}},",
            "{p0_take{f,1},{p0_field{p0_field{f,0},0},{p0_field{p0_field{p0_field{f,0},1},0},",
            "{p0_field{p0_field{p0_field{f,0},1},1},1}}}},",
            "if{eq{p0_field{p0_field{p0_field{f,0},1},1},0},",
            "{p0_take{f,1},{p0_field{p0_field{f,0},0},{p0_field{p0_field{p0_field{f,0},1},0},{0,2}}}},",
            "scan{{{add{p0_field{p0_field{f,0},0},1},",
            "{add{p0_field{p0_field{p0_field{f,0},1},0},p0_task_read{p0_import{0},p0_field{p0_field{f,0},0}}},",
            "sub{p0_field{p0_field{p0_field{f,0},1},1},1}}},",
            "p0_write{p0_take{f,1},p0_field{p0_field{f,0},0},",
            "add{p0_field{p0_field{p0_field{f,0},1},0},p0_task_read{p0_import{0},p0_field{p0_field{f,0},0}}}}}}}}}\n",
            "fn{report,{e},p0_field{{{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{e,1},0},",
            "{p0_field{p0_field{p0_field{p0_field{e,1},1},1},1},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},",
            "add{add{p0_read{p0_field{e,0},0},mul{p0_read{p0_field{e,0},1},1000}},",
            "add{mul{p0_read{p0_field{e,0},2},1000000},mul{p0_read{p0_field{e,0},3},1000000000}}}}}}},",
            "p0_drop{p0_take{e,0}}},0}}"
        );
        const HOLD: &str = concat!(
            "fn{main,{n},fin{hold{{n,p0_zero{n}}}}}\n",
            "fn{hold,{f},if{eq{p0_field{f,0},0},{p0_length{p0_field{f,1}},p0_take{f,1}},",
            "hold{{sub{p0_field{f,0},1},p0_take{f,1}}}}}\n",
            "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
        );
        const FUNDED: P0S1Profile = P0S1Profile { root_records: 3,
            setup_request_bytes: 8_388_608, payload_request_bytes: 4096,
            initialization_words: 1_048_576, terminal_records: 20 };
        const A_K2: [i64; 36] = [1, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];
        const A_K3: [i64; 66] = [1, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 1];
        const C_K2_M8: [i64; 36] = [1, 1, 8, 8, 8, 1, 8, 8, 1, 8, 8, 8, 8, 1, 8, 8, 8, 8, 8, 8, 1, 1, 1, 1, 8, 8, 1, 8, 1, 8, 8, 8, 1, 8, 8, 8];
        const N2_A_K2_C03: [i64; 36] = [1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];

        fn compile_observed_loop(source: &str) -> (native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
            let (artifact, entry, _) = compile_observed_loop_with_source(source);
            (artifact, entry)
        }
        fn compile_observed_loop_with_source(source: &str) -> (native_jit::JitArtifact,
            Loom::lir::ids::LirFunctionId, (usize, usize, usize)) {
            let file = P0S1SourceFile::new(source);
            let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime().unwrap();
            let context = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
                vec!["codex".into(), "native-l1-r2".into()], vec!["main".into()], vec![]).unwrap();
            let module = Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context, target.clone(),
                Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                    path_states: 16_384, steps: 1_048_576 }).unwrap();
            let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
            // The Interpreter identifies the source callable only; it never
            // executes the loop/main body or supplies the result oracle.
            let entry = {
                let mut interpreter = Interpreter::validate(&module).unwrap();
                let root_profile = p0_s1_interpreter_profile(&interpreter, initializer,
                    P0S1Profile::single(0).unwrap());
                let values = interpreter.initialize_p0_s1_root(initializer, root_profile).unwrap();
                let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = values.as_slice()
                    else { panic!("complete private source callable") };
                let entry = *entry; interpreter.release_root(environment).unwrap();
                interpreter.finish().unwrap(); entry
            };
            // Capture only structural counts while the same logical authority
            // is still owned here, then move that authority into legalization.
            let mut source_facts = (0usize, 0usize, 0usize);
            for function in module.functions.values().filter(|function| function.blocks.len() > 1) {
                source_facts.0 += 1;
                let block_of = |instruction| function.blocks.iter().find_map(|(block, data)|
                    data.instructions.contains(&instruction).then_some(block));
                for (id, instruction) in function.instructions.iter() {
                    let Loom::lir::inst::Instruction::P0S2 { operation: Loom::lir::types::P0S2Operation::ReadTask,
                        operands } = &instruction.operation else { continue; };
                    let Loom::lir::function::ValueDefinition::InstructionResult { instruction: import, .. }
                        = function.values[operands[0]].definition else { panic!("task read lacks Import source") };
                    assert!(matches!(function.instructions[import].operation,
                        Loom::lir::inst::Instruction::P0S2 { operation: Loom::lir::types::P0S2Operation::Import, .. }));
                    source_facts.1 += 1;
                    source_facts.2 += usize::from(block_of(import) != block_of(id));
                }
            }
            let legal = Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
                OwnershipValidatedLirModule::validate(module).unwrap(), &target).unwrap();
            (native_jit::compile_observed(legal).unwrap(), entry, source_facts)
        }
        fn loop_values(source: &str, cases: &[(i64, i64)]) {
            let (artifact, entry) = compile_observed_loop(source);
            let plan = artifact.native_l1_plan_for_test(entry).unwrap();
            for &(n, expected) in cases {
                let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(n)],
                    [&[], &[]], n, 1024, FUNDED).unwrap();
                assert_eq!(done.status, 0); assert_eq!(done.values, [NativeScalar::I64(expected)]);
                super::super::p0_s1_closed(done.store, 3);
                assert_eq!(done.word_request, plan.frames[0].request_bytes().unwrap());
                assert_eq!(done.frame_words, plan.frames[0].frame_words);
                assert_eq!(done.transfer_words, plan.frames[0].transfer_words);
                assert_eq!(done.word_cleanup_status, 0); assert_eq!(done.word_deallocation_returns, 1);
                assert_ne!(done.word_base, 0); assert_eq!(done.word_alignment, 8);
                assert_eq!(done.captures_deallocated, plan.capture_descriptors.len());
                assert_eq!(done.runtime_capacities_before, done.runtime_capacities_after);
                assert_eq!(done.ticket_slots, 1024); assert_ne!(done.ticket_base, 0);
                assert!(done.tickets_issued <= done.ticket_slots); assert_eq!(done.helper_failure, None);
                assert_eq!(done.first_status_before_fallback, 0);
                assert_eq!(done.sequence_cleanup_status, Some(0)); assert_eq!(done.sequence_cleanup_calls, 1);
                assert_eq!(artifact.runtime_state().live_objects, 0);
                assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
            }
            assert!(artifact.audit(plan.frames[0].function).unwrap().backward_edges > 0);
        }
        #[test]
        fn native_l1_countdown_executes_generated_header_and_backedge() {
            loop_values(COUNT, &[(0, 0), (1, 1), (5, 5), (224, 224)]);
        }
        #[test]
        fn native_l1_nested_frame_executes_generated_parallel_phis() {
            loop_values(WALK, &[(0, 0), (1, 1), (4, 4)]);
        }
        #[test]
        fn native_l1_multiple_exits_execute_generated_join() {
            loop_values(FIND, &[(0, 0), (1, 0), (4, 1)]);
        }

        fn check_comb(costs: &[i64], n: i64, q: i64, report: i64, q_left: i64) {
            for (source, expected) in [(COMB, vec![NativeScalar::I64(report)]),
                (COMB_QL, vec![NativeScalar::I64(report), NativeScalar::I64(q_left)])] {
                let (artifact, entry) = compile_observed_loop(source);
                let input = [n, q];
                let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(224)],
                    [costs, &input], 224, 65_536, FUNDED).unwrap();
                assert_eq!(done.status, 0); assert_eq!(done.values, expected);
                super::super::p0_s1_closed(done.store, 3);
                assert_eq!(done.captures_deallocated, 2);
                assert!(done.frame_words > 15); assert!(done.transfer_words >= 15);
                assert_eq!(done.word_request, 8 * (done.frame_words + done.transfer_words));
                assert_ne!(done.word_base, 0); assert_eq!(done.word_alignment, 8);
                assert_eq!(done.word_cleanup_status, 0); assert_eq!(done.word_deallocation_returns, 1);
                assert_eq!(done.runtime_capacities_before, done.runtime_capacities_after);
                assert!(done.tickets_issued > 3); assert!(done.tickets_issued <= 65_536);
                assert_eq!(done.ticket_slots, 65_536); assert_ne!(done.ticket_base, 0);
                assert_eq!(done.helper_failure, None); assert_eq!(done.first_status_before_fallback, 0);
                assert_eq!(done.sequence_cleanup_status, Some(0)); assert_eq!(done.sequence_cleanup_calls, 1);
                assert_eq!(artifact.runtime_state().live_objects, 0);
                assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
            }
        }
        #[test]
        fn native_demo1_p1_a_k2_exact_report_and_q_left() {
            check_comb(&A_K2, 9, 3061, 18683383668909059, 2749);
        }
        #[test]
        fn native_demo1_p2_a_k3_exact_report_and_q_left() {
            check_comb(&A_K3, 12, 9967, 19045439270899616, 9302);
        }
        #[test]
        fn native_demo1_p3_c_k2_m8_exact_report_and_q_left() {
            check_comb(&C_K2_M8, 9, 3061, 18683383668909059, 2749);
        }
        #[test]
        fn native_demo1_f4_u_minus_1_suspends_as_program_data() {
            check_comb(&A_K2, 9, 311, 6639944757198482, 0);
        }
        #[test]
        fn native_demo1_f5_exact_u_completes_as_program_data() {
            check_comb(&A_K2, 9, 312, 18683383668909059, 0);
        }
        #[test]
        fn native_demo1_n2_c03_exact_no_recipe_match() {
            check_comb(&N2_A_K2_C03, 9, 3061, 4426629838132321, 2788);
        }
        #[test]
        fn native_demo1_p6_native_reads_cross_scalar_if_joins() {
            let (artifact, entry, source_facts) = compile_observed_loop_with_source(COMB);
            let plan = artifact.native_l1_plan_for_test(entry).unwrap();
            let audit = artifact.audit(plan.frames[0].function).unwrap();
            assert!(audit.verified); assert!(audit.backward_edges > 0);
            assert!(audit.branch_edges > 0); assert!(audit.max_block_parameter_components >= 15);
            // All six numeric cases execute these joins; this selector also
            // binds the exact native helper/source structural correspondence.
            artifact.validate_retained_authority().unwrap();
            assert_eq!(source_facts.0, 1); assert!(source_facts.1 >= 4); assert!(source_facts.2 > 0);
            let input = [9, 3061];
            let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(224)],
                [&A_K2, &input], 224, 65_536, FUNDED).unwrap();
            assert_eq!(done.status, 0); assert_eq!(done.values, [NativeScalar::I64(18683383668909059)]);
            super::super::p0_s1_closed(done.store, 3);
        }
        #[test]
        fn native_l1_deficient_setup_refuses_before_native_effects() {
            let (artifact, entry) = compile_observed_loop(COUNT);
            let before = artifact.runtime_state();
            let short = P0S1Profile { setup_request_bytes: 0, ..FUNDED };
            assert!(artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(5)],
                [&[], &[]], 5, 1024, short).is_err());
            assert_eq!(artifact.runtime_state(), before);
        }
        #[test]
        fn native_l1_ticket_exhaustion_cleans_current_generation_after_first_status() {
            let (artifact, entry) = compile_observed_loop(COUNT);
            let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(5)],
                [&[], &[]], 5, 3, FUNDED).unwrap();
            assert_eq!(done.status, P0S2Failure::PreparedPopulation.status()); assert!(done.values.is_empty());
            assert_eq!(done.first_status_before_fallback, done.status);
            assert_eq!(done.sequence_cleanup_status, Some(done.status)); assert_eq!(done.sequence_cleanup_calls, 1);
            assert_eq!(done.word_cleanup_status, done.status); assert_eq!(done.word_deallocation_returns, 1);
            assert_eq!(done.helper_failure, Some(P0S2Failure::PreparedPopulation));
            assert_eq!(done.tickets_issued, 3); super::super::p0_s1_closed(done.store, 3);
            assert_eq!(done.runtime_capacities_before, done.runtime_capacities_after);
            assert_eq!(artifact.runtime_state().live_objects, 0);
        }
        #[test]
        fn native_l1_integer_failure_selects_status_before_native_cleanup() {
            let source = COUNT.replace("add{p0_field{p0_field{f,0},1},1}",
                "add{p0_field{p0_field{f,0},1},4611686018427387904}");
            let (artifact, entry) = compile_observed_loop(&source);
            let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(2)],
                [&[], &[]], 2, 1024, FUNDED).unwrap();
            assert_eq!(done.status, Loom::lir::status::STATUS_INTEGER_OVERFLOW); assert!(done.values.is_empty());
            assert_eq!(done.first_status_before_fallback, done.status);
            assert_eq!(done.sequence_cleanup_status, Some(done.status)); assert_eq!(done.sequence_cleanup_calls, 1);
            assert_eq!(done.word_cleanup_status, done.status); assert_eq!(done.word_deallocation_returns, 1);
            super::super::p0_s1_closed(done.store, 3); assert_eq!(artifact.runtime_state().live_objects, 0);
        }

        #[test]
        fn native_l1_hold_moves_one_arena_through_header_and_exit() {
            loop_values(HOLD, &[(0, 0), (1, 1), (4, 4)]);
        }
        #[test]
        fn native_l1_scan_executes_task_reads_writes_and_fuel_as_data() {
            let (artifact, entry) = compile_observed_loop(SCAN);
            for (q, expected) in [(0, vec![0, 0, 2, 0, 0]),
                (2, vec![34, 2, 2, 0, 34_011]), (5, vec![112, 4, 1, 1, 112_071_034_011])] {
                let fuel = [q];
                let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(4)],
                    [&[11, 23, 37, 41], &fuel], 4, 1024, FUNDED).unwrap();
                assert_eq!(done.status, 0);
                assert_eq!(done.values, expected.into_iter().map(NativeScalar::I64).collect::<Vec<_>>());
                super::super::p0_s1_closed(done.store, 3);
                assert_eq!(done.captures_deallocated, 2);
                assert_eq!(done.runtime_capacities_before, done.runtime_capacities_after);
                assert_eq!(done.sequence_cleanup_status, Some(0)); assert_eq!(done.sequence_cleanup_calls, 1);
                assert_eq!(done.word_deallocation_returns, 1); assert_eq!(artifact.runtime_state().live_objects, 0);
            }
        }
        #[test]
        fn native_l1_scan_index_failure_preserves_first_status_and_disposes_arena() {
            let (artifact, entry) = compile_observed_loop(SCAN);
            let done = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(4)],
                [&[11, 23], &[5]], 4, 1024, FUNDED).unwrap();
            assert_eq!(done.status, P0S2Failure::Index.status()); assert!(done.values.is_empty());
            assert_eq!(done.helper_failure, Some(P0S2Failure::Index));
            assert_eq!(done.sequence_cleanup_status, Some(done.status)); assert_eq!(done.sequence_cleanup_calls, 1);
            assert_eq!(done.word_cleanup_status, done.status); assert_eq!(done.word_deallocation_returns, 1);
            super::super::p0_s1_closed(done.store, 3); assert_eq!(artifact.runtime_state().live_objects, 0);
            assert_eq!(done.runtime_capacities_before, done.runtime_capacities_after);
        }

        #[test]
        fn native_l1_extent_mismatch_refuses_before_preparation() {
            let (artifact, entry) = compile_observed_loop(COUNT);
            let before = artifact.runtime_state();
            let error = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(5)],
                [&[], &[]], 4, 1024, FUNDED).err().expect("extent correspondence must refuse");
            assert!(error.to_string().contains("outside the internal L1 test entrance shape"));
            assert_eq!(artifact.runtime_state(), before);
        }
        #[test]
        fn native_l1_unobserved_export_cannot_enter_prepared_test_scope() {
            let (artifact, entry) = super::compile_loop(COUNT);
            let before = artifact.runtime_state();
            let error = artifact.invoke_native_l1_for_test(entry, &[NativeScalar::I64(5)],
                [&[], &[]], 5, 1024, FUNDED).err().expect("failure-selection observation is required");
            assert!(error.to_string().contains("requires observed failure selection"));
            assert_eq!(artifact.runtime_state(), before);
        }

        mod cuts_r3 {
            use super::*;
            use Loom::lir::types::P0S1Failure;
            use native_jit::{NativeL1Control, NativeL1Cuts, WordMutation};

            // Each test owns its compiled module. Only code and retained proof
            // metadata survive a case; every prefix gets a new runtime domain
            // and the unchanged entrance constructs its own stores/controllers.
            struct CompiledLoop {
                artifact: native_jit::JitArtifact,
                entry: Loom::lir::ids::LirFunctionId,
            }
            impl CompiledLoop {
                fn new(source: &str) -> Self {
                    let (artifact, entry) = compile_observed_loop(source);
                    Self { artifact, entry }
                }
                fn fresh(&mut self) -> (&native_jit::JitArtifact, Loom::lir::ids::LirFunctionId) {
                    self.artifact.replace_runtime_for_l1_test();
                    (&self.artifact, self.entry)
                }
            }
            #[cfg(test)]
            mod nw05 {
                use super::*;

                // Literal source-derived covered entrance thresholds; not helper output.
                const EXACT: P0S1Profile = P0S1Profile {
                    root_records: 3,
                    setup_request_bytes: 3_187_424,
                    payload_request_bytes: 8,
                    initialization_words: 137_289,
                    terminal_records: 20,
                };

                fn count_map(artifact: &native_jit::JitArtifact, entry: Loom::lir::ids::LirFunctionId) {
                    artifact.validate_retained_authority().unwrap();
                    let plan = artifact.native_l1_plan_for_test(entry).unwrap();
                    eprintln!(
                        "NW05 R1 COUNT retained entry={entry:?} capture_sites={:?} descriptors={:?} call_occurrences={:?}",
                        plan.capture_sites, plan.capture_descriptors, plan.call_occurrences
                    );
                    assert_eq!(plan.entry, entry);
                    assert_eq!(plan.arena_host_argument, 0);
                    assert_eq!(plan.physical_abi.host_parameters.components.len(), 1);
                    assert_eq!(
                        plan.physical_abi.host_parameters.components[0].ty,
                        LirType::I64
                    );
                    assert_eq!(plan.physical_abi.host_results.components.len(), 1);
                    assert_eq!(
                        plan.physical_abi.host_results.components[0].ty,
                        LirType::I64
                    );
                    // Two actual constructor sites: the count factory's empty Curry and
                    // main's let-body Curry capturing n. Sites are not scalar positions.
                    assert_eq!(plan.capture_sites.len(), 2);
                    assert_ne!(plan.capture_sites[0], plan.capture_sites[1]);
                    assert_eq!(plan.capture_descriptors.len(), 2);
                    assert_ne!(plan.capture_descriptors[0], plan.capture_descriptors[1]);
                    // Entry, global count factory, loop helper, and generated let helper.
                    assert_eq!(plan.call_occurrences.len(), 4);
                    assert!(plan.call_occurrences.iter().all(|(_, count)| *count == 1));
                    assert!(!plan.requires_s2_helpers);
                    let [frame] = plan.frames.as_slice() else {
                        panic!("COUNT must have one frame");
                    };
                    assert!(
                        plan.call_occurrences
                            .iter()
                            .any(|(function, _)| *function == frame.function)
                    );
                    assert_eq!((frame.frame_words, frame.transfer_words), (31, 3));
                    assert_eq!(frame.request_bytes().unwrap(), 272);
                    assert_eq!(frame.slots.iter().map(|slot| slot.words).sum::<usize>(), 31);
                    let mut widths: Vec<_> = frame.edges.iter().map(|edge| edge.cells.len()).collect();
                    widths.sort_unstable();
                    assert_eq!(widths, [1, 1, 2, 3, 3]);
                    let mut blocks = std::collections::HashSet::new();
                    for edge in &frame.edges {
                        blocks.insert(edge.source_block);
                        blocks.insert(edge.target_block);
                        assert!(
                            edge.cells
                                .iter()
                                .all(|(source, target)| *source < 31 && *target < 31)
                        );
                    }
                    assert_eq!(blocks.len(), 5);
                    // Typed branch ordinals identify the two one-word arms. The two
                    // three-word transfers share the header; the two-word edge exits.
                    let branch = frame
                        .edges
                        .iter()
                        .find(|edge| edge.successor_ordinal == 1)
                        .unwrap();
                    assert_eq!(branch.cells.len(), 1);
                    let arms: Vec<_> = frame
                        .edges
                        .iter()
                        .filter(|edge| edge.source_block == branch.source_block)
                        .collect();
                    assert_eq!(arms.len(), 2);
                    assert!(arms.iter().all(|edge| edge.cells.len() == 1));
                    let incoming: Vec<_> = frame
                        .edges
                        .iter()
                        .filter(|edge| edge.target_block == branch.source_block)
                        .collect();
                    assert_eq!(incoming.len(), 2);
                    assert!(incoming.iter().all(|edge| edge.cells.len() == 3));
                    assert_eq!(artifact.audit(frame.function).unwrap().block_count, 5);
                    assert!(artifact.audit(frame.function).unwrap().backward_edges > 0);
                }

                fn exact_count(compiled: &mut CompiledLoop) {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts::default());
                    let arguments = [NativeScalar::I64(1)];
                    let tasks: [&[i64]; 2] = [&[], &[]];
                    let inputs_before = (arguments, tasks);
                    let done = artifact
                        .invoke_native_l1_controlled_for_test(
                            entry,
                            &arguments,
                            tasks,
                            1,
                            8,
                            EXACT,
                            Some(&control),
                        )
                        .expect("independent exact COUNT covered profile");
                    assert_eq!(done.status, 0);
                    assert_eq!(done.values, [NativeScalar::I64(1)]);
                    assert_eq!((arguments, tasks), inputs_before);
                    assert!(control.generated_returned.get());
                    // runtime::allocate counts RC environment constructors; NewZero
                    // is a separate sequence constructor and does not increment this field.
                    assert_eq!(control.constructor_calls.get(), 2);
                    assert_eq!(control.first_status.get(), 0);
                    assert_eq!(done.helper_failure, None);
                    assert_eq!(done.first_status_before_fallback, 0);
                    assert_eq!(done.sequence_cleanup_status, Some(0));
                    assert_eq!(done.sequence_cleanup_calls, 1);
                    assert_eq!(control.prefix_cleanup_status.get(), Some(0));
                    assert!(!control.mutation_reached.get());
                    assert!(!control.abandonment_reached.get());
                    assert!(!control.observer_failed.get());
                    assert_eq!((done.frame_words, done.transfer_words), (31, 3));
                    assert_eq!(
                        (
                            done.word_request,
                            done.word_alignment,
                            done.word_deallocation_returns
                        ),
                        (272, 8, 1)
                    );
                    assert_eq!(done.word_cleanup_status, 0);
                    assert_ne!(done.word_base, 0);
                    assert_eq!(done.captures_deallocated, 2);
                    assert_eq!((done.tickets_issued, done.ticket_slots), (6, 8));
                    assert_ne!(done.ticket_base, 0);
                    assert_eq!(
                        (
                            done.store.published_roots,
                            done.store.released_roots,
                            done.store.live_roots
                        ),
                        (3, 3, 0)
                    );
                    assert_eq!(
                        (
                            done.store.backing_allocations,
                            done.store.backing_deallocations
                        ),
                        (1, 1)
                    );
                    assert_eq!(
                        (
                            done.store.metadata_request_bytes,
                            done.store.metadata_released_bytes,
                            done.store.initialized_bytes
                        ),
                        (96, 96, 8)
                    );
                    // This checkpoint pair starts AFTER preparation, not at fresh runtime.
                    assert_eq!(
                        done.runtime_capacities_before,
                        done.runtime_capacities_after
                    );
                    assert_eq!(artifact.runtime_state().live_objects, 0);
                    assert_eq!(artifact.runtime_state().current_recursion_depth, 0);

                    let records = control.records.get();
                    assert_eq!(records[0].identity, done.word_base);
                    assert_eq!(records[5].identity, done.ticket_base);
                    for (site, record) in records.iter().enumerate() {
                        if [0, 1, 2, 3, 4, 5].contains(&site) {
                            assert_eq!(
                                (record.attempts, record.acquisitions, record.returns),
                                (1, 1, 1)
                            );
                            assert_ne!(record.identity, 0);
                            assert_eq!(record.alignment, 8);
                            assert!(record.request > 0);
                            // The empty native payload requests 32 + max(0,1) = 33
                            // bytes, align 8. Layout size need not be a multiple of align.
                            if site != 3 {
                                assert_eq!(record.request % 8, 0);
                            }
                            assert_eq!(record.status_before_release, 0);
                            match site {
                                0 => assert_eq!(record.request, 272),
                                // Root definitions precede helpers; capture descriptors follow
                                // function order. Native code is a separate component.
                                3 => assert_eq!(record.request, 33),
                                4 => assert_eq!(record.request, 40),
                                5 => assert_eq!(record.request, 256),
                                1 | 2 => {} // actual type Layout requests printed, never guessed
                                _ => unreachable!(),
                            }
                            eprintln!(
                                "NW05 EXACT outer site={site} acquisition_identity={} request={} alignment={} acquisitions={} deallocation_returns={} status_before_release={}",
                                record.identity,
                                record.request,
                                record.alignment,
                                record.acquisitions,
                                record.returns,
                                record.status_before_release
                            );
                        } else {
                            assert_eq!(*record, Default::default(), "unused outer site {site}");
                        }
                    }
                    // Both raw grants were acquired simultaneously before native entry.
                    assert_ne!(records[3].identity, records[4].identity);
                    let prefix = control.prefix.get();
                    assert_eq!(
                        (
                            prefix.attempts,
                            prefix.attempt_count,
                            prefix.acquisition_count
                        ),
                        ((1 << 5) | (1 << 8), 2, 2)
                    );
                    for (site, record) in prefix.records.iter().enumerate() {
                        if site == 5 || site == 8 {
                            assert_eq!((record.acquired, record.released), (1, 1));
                            assert!(record.request_known);
                            assert_eq!(record.requested_bytes, if site == 5 { 96 } else { 8 });
                            assert_eq!(record.alignment, 8);
                            assert_ne!(record.identity, 0);
                            assert_eq!(record.release_identity, record.identity);
                            assert_eq!(
                                (record.attempt_ordinal, record.acquisition_ordinal),
                                if site == 5 { (1, 1) } else { (2, 2) }
                            );
                            eprintln!(
                                "NW05 EXACT prefix site={site} acquisition_identity={} release_identity={} request={} alignment={} acquired={} released={}",
                                record.identity,
                                record.release_identity,
                                record.requested_bytes,
                                record.alignment,
                                record.acquired,
                                record.released
                            );
                        } else {
                            assert_eq!(*record, Default::default(), "unused prefix site {site}");
                        }
                    }
                    control.assert_disposed();
                    eprintln!(
                        "NW05 EXACT result=1 status=0 tickets=6 slots=8 store=3/3/0 capacities_post_preparation={:?} capacities_post_owner_finish={:?} live_objects=0 recursion=0",
                        done.runtime_capacities_before, done.runtime_capacities_after
                    );
                }

                fn early_one_short(
                    compiled: &mut CompiledLoop,
                    label: &str,
                    profile: P0S1Profile,
                    field: usize,
                    error_text: &str,
                ) {
                    let expected = [3, 3_187_424, 8, 137_289, 20];
                    let actual = [
                        u64::from(profile.root_records),
                        profile.setup_request_bytes,
                        profile.payload_request_bytes,
                        profile.initialization_words,
                        u64::from(profile.terminal_records),
                    ];
                    for index in 0..5 {
                        assert_eq!(
                            actual[index],
                            expected[index] - u64::from(index == field),
                            "exactly one field shortened"
                        );
                    }
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts::default());
                    let arguments = [NativeScalar::I64(1)];
                    let tasks: [&[i64]; 2] = [&[], &[]];
                    let inputs_before = (arguments, tasks);
                    let before = artifact.runtime_state();
                    let error = artifact
                        .invoke_native_l1_controlled_for_test(
                            entry,
                            &arguments,
                            tasks,
                            1,
                            8,
                            profile,
                            Some(&control),
                        )
                        .err()
                        .expect("isolated one-short must refuse before acquisition");
                    assert!(matches!(
                        error,
                        native_jit::NativeJitError::InvalidInvocation(_)
                    ));
                    assert_eq!(
                        error.to_string(),
                        error_text,
                        "{label}: exact owning preparation refusal"
                    );
                    assert_eq!(
                        control.first_status.get(),
                        9,
                        "source fixed status; no distinct payload/init status here"
                    );
                    assert_eq!(
                        artifact.runtime_state(),
                        before,
                        "{label}: complete runtime snapshot unchanged"
                    );
                    assert_eq!((arguments, tasks), inputs_before);
                    assert_eq!(control.records.get(), [Default::default(); 16]);
                    assert_eq!(control.prefix.get(), Default::default());
                    assert_eq!(
                        (control.helper_calls.get(), control.constructor_calls.get()),
                        (0, 0)
                    );
                    assert_eq!(control.prefix_cleanup_status.get(), None);
                    assert!(!control.generated_returned.get());
                    assert!(!control.mutation_reached.get());
                    assert_eq!(control.retired_word.get(), None);
                    assert!(!control.abandonment_reached.get());
                    assert!(!control.observer_failed.get());
                    assert_eq!(artifact.runtime_state().live_objects, 0);
                    assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
                    control.assert_disposed();
                    eprintln!(
                        "NW05 {label} first_status=9 error={error} outer_attempts=0 prefix_attempts=0 helpers=0 constructors=0 generated_returned=false runtime_unchanged=true"
                    );
                }

                #[test]
                fn native_count_exact_then_combined_setup_payload_init_one_shorts_and_terminal_before_acquisition()
                 {
                    // COUNT-only compilation and one genuine exact positive shared by all
                    // four one-field variants. Each of the five cases gets a fresh domain.
                    let mut compiled = CompiledLoop::new(COUNT);
                    count_map(&compiled.artifact, compiled.entry);
                    exact_count(&mut compiled);
                    let combined =
                        "invalid native invocation: L1 preparation: P0-S1 setup request is not funded";
                    early_one_short(
                        &mut compiled,
                        "COMBINED/setup_one_short",
                        P0S1Profile {
                            setup_request_bytes: 3_187_423,
                            ..EXACT
                        },
                        1,
                        combined,
                    );
                    early_one_short(
                        &mut compiled,
                        "COMBINED/payload_one_short",
                        P0S1Profile {
                            payload_request_bytes: 7,
                            ..EXACT
                        },
                        2,
                        combined,
                    );
                    early_one_short(
                        &mut compiled,
                        "COMBINED/initialization_one_short",
                        P0S1Profile {
                            initialization_words: 137_288,
                            ..EXACT
                        },
                        3,
                        combined,
                    );
                    early_one_short(
                        &mut compiled,
                        "TERMINAL/one_short",
                        P0S1Profile {
                            terminal_records: 19,
                            ..EXACT
                        },
                        4,
                        "invalid native invocation: L1 preparation: P0-S1 terminal cleanup is not prepaid",
                    );
                }
            }
            fn baseline() -> CompiledLoop {
                let mut compiled = CompiledLoop::new(COMB);
                let (artifact, entry) = compiled.fresh();
                let control = NativeL1Control::new(NativeL1Cuts::default());
                let input = [9, 3061];
                let done = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(224)],
                    [&A_K2, &input], 224, 65_536, FUNDED, Some(&control)).unwrap();
                assert_eq!(done.status, 0); assert_eq!(done.values, [NativeScalar::I64(18683383668909059)]);
                assert_eq!(control.constructor_calls.get(), 2); assert!(control.helper_calls.get() > 3);
                assert!(control.generated_returned.get()); assert_eq!(control.first_status.get(), 0);
                assert_eq!(done.sequence_cleanup_status, Some(0));
                super::super::super::p0_s1_closed(done.store, 3); control.assert_disposed();
                assert_eq!(artifact.runtime_state().live_objects, 0);
                compiled
            }
            fn check_failure(artifact: &native_jit::JitArtifact,
                done: &native_jit::NativeL1RunEvidence,
                control: &NativeL1Control) {
                assert_ne!(done.status, 0); assert!(done.values.is_empty());
                assert!(control.generated_returned.get()); assert_eq!(control.first_status.get(), done.status);
                assert_eq!(done.first_status_before_fallback, done.status);
                assert_eq!(done.word_cleanup_status, done.status); assert_eq!(done.word_deallocation_returns, 1);
                if let Some(status) = done.sequence_cleanup_status { assert_eq!(status, done.status); }
                assert_eq!(control.prefix_cleanup_status.get(), Some(done.status));
                control.assert_disposed(); assert_eq!(artifact.runtime_state().live_objects, 0);
                assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
            }
            #[test]
            fn native_l1_individual_acquisition_faults_release_exact_prefix_after_first_status() {
                let mut compiled = baseline();
                for site in 0..=5 { for after in [false, true] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts { acquisition: Some((site, after)), ..Default::default() });
                    let input = [9, 3061];
                    let error = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(224)],
                        [&A_K2, &input], 224, 65_536, FUNDED, Some(&control)).err().expect("named acquisition refuses");
                    assert!(error.to_string().contains("preparation")); assert!(!control.generated_returned.get());
                    assert_eq!(control.first_status.get(), P0S1Failure::Allocation.status());
                    let record = control.records.get()[site]; assert_eq!(record.attempts, 1);
                    assert_eq!(record.acquisitions, usize::from(after)); control.assert_disposed();
                    assert_eq!(artifact.runtime_state().live_objects, 0);
                } }
                for site in 5..=8 { for after in [false, true] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts { backing: Some((site, after)), ..Default::default() });
                    let input = [9, 3061];
                    let error = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(224)],
                        [&A_K2, &input], 224, 65_536, FUNDED, Some(&control)).err().expect("named backing boundary refuses");
                    assert!(error.to_string().contains("core preparation")); assert!(!control.generated_returned.get());
                    assert_eq!(control.first_status.get(), P0S1Failure::Allocation.status());
                    let record = control.prefix.get().records[site as usize]; assert_eq!(record.attempt_ordinal, site - 4);
                    assert_eq!(record.acquired, u8::from(after));
                    assert_eq!(control.prefix_cleanup_status.get(), Some(P0S1Failure::Allocation.status()));
                    control.assert_disposed(); assert_eq!(artifact.runtime_state().live_objects, 0);
                } }
            }
            fn constructor_cut(ordinal: usize) {
                let mut compiled = baseline();
                for (index, source) in [COMB, COMB_QL].into_iter().enumerate() {
                    if index != 0 { compiled = CompiledLoop::new(source); }
                    for after in [false, true] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts { constructor: Some((ordinal, after)), ..Default::default() });
                    let input = [9, 3061];
                    let done = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(224)],
                        [&A_K2, &input], 224, 65_536, FUNDED, Some(&control)).unwrap();
                    assert_eq!(control.constructor_calls.get(), ordinal + 1);
                    assert_eq!(done.status, P0S1Failure::Allocation.status());
                    check_failure(&artifact, &done, &control);
                    super::super::super::p0_s1_closed(done.store, 2);
                } }
            }
            #[test]
            fn native_comb_first_constructor_cut_fixes_status_before_raw_or_rc_disposal() { constructor_cut(0); }
            #[test]
            fn native_comb_second_constructor_cut_fixes_status_before_raw_or_rc_disposal() { constructor_cut(1); }
            #[test]
            fn native_l1_context_and_state_provider_faults_preserve_first_status() {
                let mut compiled = baseline();
                for site in [1, 2] { for after in [false, true] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts { acquisition: Some((site, after)), ..Default::default() });
                    let input = [9, 3061];
                    assert!(artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(224)],
                        [&A_K2, &input], 224, 65_536, FUNDED, Some(&control)).is_err());
                    assert_eq!(control.first_status.get(), P0S1Failure::Allocation.status());
                    assert_eq!(control.records.get()[site].attempts, 1); control.assert_disposed();
                    assert!(!control.generated_returned.get()); assert_eq!(artifact.runtime_state().live_objects, 0);
                } }
            }
            #[test]
            fn native_l1_terminal_deficits_fix_exact_status_before_any_acquisition() {
                baseline();
                let mut compiled = CompiledLoop::new(COUNT);
                for terminal_records in [0, 1, 19] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts::default());
                    let before = artifact.runtime_state();
                    let error = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(0)],
                        [&[], &[]], 0, 1024, P0S1Profile { terminal_records, ..FUNDED }, Some(&control))
                        .err().expect("literal terminal deficit");
                    assert!(error.to_string().contains("L1 preparation"));
                    assert_eq!(control.first_status.get(), P0S1Failure::TerminalBudget.status());
                    assert!(control.records.get().iter().all(|record| record.attempts == 0));
                    assert_eq!(artifact.runtime_state(), before); control.assert_disposed();
                }
            }
            fn corrupt_word(words: WordMutation, expected: P0S2Failure) {
                baseline();
                let mut compiled = CompiledLoop::new(COUNT);
                let (artifact, entry) = compiled.fresh();
                let control = NativeL1Control::new(NativeL1Cuts { words, ..Default::default() });
                let done = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(5)],
                    [&[], &[]], 5, 1024, FUNDED, Some(&control)).unwrap();
                assert!(control.mutation_reached.get()); assert!(control.helper_calls.get() >= 2);
                assert_eq!(done.helper_failure, Some(expected)); check_failure(&artifact, &done, &control);
                super::super::super::p0_s1_closed(done.store, 3);
            }
            #[test]
            fn native_l1_foreign_word_from_generated_helper_fails_without_dereference() { corrupt_word(WordMutation::Foreign, P0S2Failure::ForeignRoot); }
            #[test]
            fn native_l1_stale_word_from_generated_helper_keeps_current_owner_for_cleanup() { corrupt_word(WordMutation::Stale, P0S2Failure::StaleOwner); }
            #[test]
            fn native_l1_replayed_take_from_generated_helper_keeps_first_status() {
                baseline();
                let mut compiled = CompiledLoop::new(COUNT);
                let (artifact, entry) = compiled.fresh();
                let control = NativeL1Control::new(NativeL1Cuts { words: WordMutation::Replay, ..Default::default() });
                let done = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(5)],
                    [&[], &[]], 5, 1024, FUNDED, Some(&control)).unwrap();
                assert!(control.mutation_reached.get()); assert!(control.retired_word.get().is_some());
                assert!(control.helper_calls.get() >= 3); assert!(control.generated_returned.get());
                assert_eq!(done.status, P0S2Failure::StaleOwner.status());
                assert_eq!(done.helper_failure, Some(P0S2Failure::StaleOwner));
                // Two task tickets, NewZero and one successful take. The replay
                // fails before retiring the caller's installed fourth ticket.
                assert_eq!(done.tickets_issued, 4);
                // Required native release must return with a valid current owner
                // before generated return and the host's terminal disposal.
                assert_eq!(done.sequence_cleanup_calls, 1);
                assert_eq!(done.sequence_cleanup_status, Some(done.status));
                check_failure(&artifact, &done, &control);
                super::super::super::p0_s1_closed(done.store, 3);
            }
            #[test]
            fn native_l1_abandonment_after_generated_failure_disposes_current_scope() {
                baseline();
                let mut compiled = CompiledLoop::new(COUNT);
                let (artifact, entry) = compiled.fresh();
                let control = NativeL1Control::new(NativeL1Cuts { abandon_after_generated_return: true, ..Default::default() });
                let error = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(5)],
                    [&[], &[]], 5, 3, FUNDED, Some(&control)).err().expect("explicit abandonment cut");
                assert!(error.to_string().contains("controlled abandonment"));
                assert!(control.generated_returned.get()); assert!(control.abandonment_reached.get());
                assert_eq!(control.first_status.get(), P0S2Failure::PreparedPopulation.status());
                assert_eq!(control.prefix_cleanup_status.get(), Some(control.first_status.get()));
                control.assert_disposed(); assert_eq!(artifact.runtime_state().live_objects, 0);
                assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
            }
            #[test]
            fn native_l1_observer_horizons_and_panics_preserve_execution_status_before_cleanup() {
                baseline();
                let mut compiled = CompiledLoop::new(COUNT);
                for (capacity, panic_at, failed) in [(1, None, true), (2, None, true), (4, None, true),
                    (512, None, false), (512, Some(0), true), (512, Some(1), true), (512, Some(2), true)] {
                    let (artifact, entry) = compiled.fresh();
                    let control = NativeL1Control::new(NativeL1Cuts { observer_capacity: Some(capacity),
                        observer_panic_at: panic_at, ..Default::default() });
                    let done = artifact.invoke_native_l1_controlled_for_test(entry, &[NativeScalar::I64(5)],
                        [&[], &[]], 5, 3, FUNDED, Some(&control)).unwrap();
                    assert_eq!(done.status, P0S2Failure::PreparedPopulation.status());
                    assert_eq!(control.observer_failed.get(), failed); check_failure(&artifact, &done, &control);
                    super::super::super::p0_s1_closed(done.store, 3);
                }
            }
            fn legal_loop_module(source: &str) -> (Loom::lir::backend_legal::BackendLegalLirModule,
                Loom::lir::ids::LirFunctionId) {
                let file = P0S1SourceFile::new(source);
                let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime().unwrap();
                let identity = Loom::pcg::source_identity::SourceCompilationIdentityContextV1::new(
                    vec!["codex".into(), "native-l1-r3-direct".into()], vec!["main".into()], vec![]).unwrap();
                let module = Linker::new().link_p0_s1_executable_lir_for_target(file.path(), identity, target.clone(),
                    Loom::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                        path_states: 16_384, steps: 1_048_576 }).unwrap();
                let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
                let entry = {
                    let mut interpreter = Interpreter::validate(&module).unwrap();
                    let profile = p0_s1_interpreter_profile(&interpreter, initializer, P0S1Profile::single(0).unwrap());
                    let values = interpreter.initialize_p0_s1_root(initializer, profile).unwrap();
                    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = values.as_slice()
                        else { panic!("complete private source callable") };
                    let entry = *entry; interpreter.release_root(environment).unwrap(); interpreter.finish().unwrap(); entry
                };
                (Loom::compiler::storage_legalizer::legalize_private_p0_s1_storage(
                    OwnershipValidatedLirModule::validate(module).unwrap(), &target).unwrap(), entry)
            }
            #[test]
            fn native_l1_retained_frame_edge_slot_and_extent_mutations_refuse_correspondence() {
                let (module, entry) = legal_loop_module(COMB);
                let retained = module.native_l1_plans().unwrap().into_iter().find(|plan| plan.entry == entry).unwrap();
                retained.validate(&module).unwrap();
                for mutation in 0..=4 {
                    let mut plan = retained.clone();
                    match mutation {
                        0 => plan.frames[0].edges[0].cells[0].0 = plan.frames[0].frame_words,
                        1 => plan.frames[0].edges[0].cells[0].1 = plan.frames[0].frame_words,
                        2 => plan.frames[0].edges[0].successor_ordinal ^= 1,
                        3 => plan.frames[0].slots[0].offset_words += 1,
                        4 => plan.arena_host_argument += 1,
                        _ => unreachable!(),
                    }
                    let error = plan.validate(&module).unwrap_err().to_string();
                    assert!(error.contains(if mutation == 4 { "exact source extent association" }
                        else { "frame/transfer correspondence" }));
                }
            }
            #[test]
            fn native_l1_all_named_sources_recheck_header_exit_phi_and_action_plans() {
                for source in [COUNT, WALK, FIND, HOLD, SCAN, COMB, COMB_QL] {
                    let (artifact, entry) = compile_observed_loop(source);
                    artifact.validate_retained_authority().unwrap();
                    let (module, direct_entry) = legal_loop_module(source);
                    for plan in module.native_l1_plans().unwrap() { plan.validate(&module).unwrap(); }
                    assert!(module.native_l1_plans().unwrap().iter().any(|plan| plan.entry == direct_entry));
                    let plan = artifact.native_l1_plan_for_test(entry).unwrap();
                    assert_eq!(plan.frames.len(), 1); assert!(!plan.frames[0].edges.is_empty());
                    assert!(artifact.audit(plan.frames[0].function).unwrap().verified);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "managed_sum_p2_engine_tests.rs"]
mod managed_sum_p2_engine_tests;

#[cfg(test)]
#[path = "codex_h_s0001_f01_preservation.rs"]
mod s0001_f01_preservation;

#[cfg(test)]
#[path = "ost1_n1_case_tests.rs"]
mod ost1_n1_case_tests;

#[path = "codex_i_cg047_f01_tests.rs"]
mod codex_i_cg047_f01_tests;
