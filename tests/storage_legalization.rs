use Loom::compiler::closure_plan::EnvironmentStorageClass;
use Loom::compiler::linker::Linker;
use Loom::compiler::representation_classifier::RepresentationClassifier;
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::compiler::storage_legalizer::legalize_storage;
use Loom::compiler::target_layout::{NativeCallingConvention, SelectedTarget, TargetTriple};
use Loom::lir::backend_legal::{BackendInstruction, BackendLegalPrinter};
use Loom::lir::function::FunctionOrigin;
use Loom::lir::types::{AbiParameterRole, ConcreteMorphismSignature, LirType};
use Loom::lir::validated::OwnershipValidatedLirModule;
use Loom::pcg::ids::StructureId;
use Loom::pcg::module::DefinitionKind;
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

struct Structures {
    graph: StructureGraph,
    unit: StructureId,
    i64: StructureId,
    closure: StructureId,
    closure_and_i64: StructureId,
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
    Structures {
        graph,
        unit,
        i64,
        closure,
        closure_and_i64,
    }
}

fn compile(case: &str) -> Loom::lir::LirModule {
    let path = format!("tests/fixtures/lir/{case}.loom");
    let mut unclassified = Linker::new().link_unclassified(&path).unwrap();
    let fixture = structures();
    let definitions = unclassified.module.definitions.keys().collect::<Vec<_>>();
    for definition in definitions {
        let data = &unclassified.module.definitions[definition];
        let returns_closure = matches!(
            unclassified.module.graph.get_node(data.root),
            Some(MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. })
        );
        unclassified.module.definitions[definition].signature = Some(ConcreteMorphismSignature {
            source: if data.kind == DefinitionKind::GlobalInitializer {
                fixture.unit
            } else {
                fixture.closure_and_i64
            },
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
    .expect("storage fixture callable identity derivation");
    let signed = unclassified.into_signed().unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();
    SSALowerer::lower(classified).unwrap()
}

fn operations(
    module: &Loom::lir::backend_legal::BackendLegalLirModule,
    definition: Loom::pcg::ids::DefId,
) -> Vec<&BackendInstruction> {
    let function = module
        .functions
        .iter()
        .find(|(_, function)| {
            function.origin == FunctionOrigin::ClosureHelper { helper: definition }
        })
        .map(|(_, function)| function)
        .expect("closure helper was legalized");
    function
        .blocks
        .iter()
        .flat_map(|(_, block)| block.instructions.iter())
        .map(|instruction| &function.instructions[*instruction].operation)
        .collect()
}

#[test]
fn escaping_adder_uses_heap_publication_and_generated_drop_glue() {
    let module = compile("heap_make_adder");
    let plan = module
        .closure_planning
        .plans
        .iter()
        .find(|(plan_id, plan)| {
            plan.storage == EnvironmentStorageClass::RcHeap
                && module.ownership_planning.actions(*plan_id).iter().any(|action| {
                    matches!(
                        action,
                        Loom::compiler::ownership::CaptureOwnershipAction::RetainAndTransfer
                            | Loom::compiler::ownership::CaptureOwnershipAction::RetainTransferAndReleaseSource
                    )
                })
        })
        .map(|(_, plan)| plan.clone())
        .expect("returned captured closure should escape to the RC heap");
    let target = module.selected_target.clone();
    let mut legalized = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let operations = operations(&legalized, plan.owner);
    assert!(legalized.functions.iter().any(|(_, function)| {
        function.physical_abi.returns.iter().any(|result| {
            result
                .components
                .as_slice()
                .iter()
                .map(|component| component.ty)
                .eq([LirType::FunctionRef, LirType::EnvironmentRef])
        })
    }));
    assert!(legalized.functions.iter().any(|(_, function)| {
        function.physical_abi.params.iter().any(|parameter| {
            parameter.role == AbiParameterRole::HiddenEnvironment
                && parameter.components.len() == 1
                && parameter.components[0].ty == LirType::EnvironmentRef
        })
    }));
    assert!(
        operations
            .iter()
            .any(|op| matches!(op, BackendInstruction::AllocateEnvironment { .. }))
    );
    assert!(
        operations
            .iter()
            .any(|op| matches!(op, BackendInstruction::PublishHeapEnvironment { .. }))
    );
    let allocation = operations
        .iter()
        .position(|op| matches!(op, BackendInstruction::AllocateEnvironment { .. }))
        .unwrap();
    let ownership_acquisition = operations
        .iter()
        .position(|op| matches!(op, BackendInstruction::StoreOwnedCapture { .. }))
        .expect("heap environment must acquire an owned capture");
    assert!(
        allocation < ownership_acquisition,
        "heap allocation must precede capture ownership acquisition"
    );
    let descriptor = legalized.descriptor_by_layout[plan.layout].expect("heap descriptor");
    assert!(legalized.descriptors[descriptor].drop_glue.is_some());
    assert!(legalized.functions.iter().any(|(_, function)| {
        matches!(function.origin, FunctionOrigin::DropGlue { layout, .. } if layout == plan.layout)
            && function.instructions.iter().any(|(_, instruction)| {
                matches!(
                    instruction.operation,
                    BackendInstruction::TakeOwnedCaptureForDrop { .. }
                )
            })
    }));
    let actual = BackendLegalPrinter::print(&legalized);
    let golden = "tests/fixtures/lir/heap_make_adder.backend.lir";
    if std::env::var_os("UPDATE_BACKEND_GOLDENS").is_some() {
        std::fs::write(golden, &actual).unwrap();
    } else {
        let actual = actual.replace("\r\n", "\n");
        let expected = std::fs::read_to_string(golden)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(actual.trim(), expected.trim());
    }
    let owner_function = legalized
        .functions
        .iter()
        .find(|(_, function)| {
            function.origin == FunctionOrigin::ClosureHelper { helper: plan.owner }
        })
        .map(|(function, _)| function)
        .unwrap();
    let block = legalized.functions[owner_function].entry_block.unwrap();
    let publication = legalized.functions[owner_function].blocks[block]
        .instructions
        .iter()
        .position(|instruction| {
            matches!(
                legalized.functions[owner_function].instructions[*instruction].operation,
                BackendInstruction::PublishHeapEnvironment { .. }
            )
        })
        .unwrap();
    legalized.functions[owner_function].blocks[block]
        .instructions
        .remove(publication);
    assert!(legalized.validate_for_target(&target).is_err());
}

#[test]
fn legalization_rejects_a_different_target_layout_fingerprint() {
    let module = compile("heap_make_adder");
    let mut layout = module.selected_target.layout().clone();
    layout.pointer_size = 4;
    layout.pointer_alignment = 4;
    let wrong_target = SelectedTarget::new(
        TargetTriple("mismatched-test-target".into()),
        layout,
        NativeCallingConvention::SystemV,
    )
    .unwrap();
    let validated = OwnershipValidatedLirModule::validate(module).unwrap();
    assert!(matches!(
        legalize_storage(validated, &wrong_target),
        Err(Loom::compiler::storage_legalizer::LegalizationError::TargetMismatch)
    ));
}

#[test]
fn legalization_rejects_a_different_target_identity_with_the_same_layout() {
    let module = compile("heap_make_adder");
    let target = SelectedTarget::new(
        TargetTriple("same-layout-different-target".into()),
        module.selected_target.layout().clone(),
        module.selected_target.default_calling_convention(),
    )
    .unwrap();
    let validated = OwnershipValidatedLirModule::validate(module).unwrap();
    assert!(matches!(
        legalize_storage(validated, &target),
        Err(Loom::compiler::storage_legalizer::LegalizationError::TargetMismatch)
    ));
}
