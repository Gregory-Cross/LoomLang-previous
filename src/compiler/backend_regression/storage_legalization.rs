use Loom::compiler::closure_plan::EnvironmentStorageClass;
use Loom::compiler::linker::Linker;
use Loom::compiler::pipeline::{BackendRegressionPipeline as CompilerPipeline, CompilationSession};
use Loom::compiler::storage_legalizer::legalize_storage;
use Loom::compiler::target_layout::{NativeCallingConvention, SelectedTarget, TargetTriple};
use Loom::lir::backend_legal::{BackendInstruction, BackendLegalPrinter};
use Loom::lir::function::FunctionOrigin;
use Loom::lir::types::{AbiParameterRole, LirType};
use Loom::lir::validated::OwnershipValidatedLirModule;

fn compile(case: &str) -> Loom::lir::LirModule {
    let path = format!("tests/fixtures/lir/{case}.loom");
    Linker::new().link(&path).unwrap()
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
fn canonical_pipeline_legalizes_representative_source_programs() {
    let cases = [
        "double_plus_one",
        "make_adder",
        "captured_tail_recursion",
        "native_division",
        "recursive_failure",
        "native_sum_case",
        "heap_make_adder",
    ];

    for case in cases {
        let path = format!("tests/fixtures/lir/{case}.loom");
        let program = Linker::new()
            .link_unclassified(&path)
            .unwrap_or_else(|error| panic!("failed to link {case}: {error:#}"));
        let session = CompilationSession::host_default();
        let legalized = CompilerPipeline::new(&session)
            .compile_to_backend_legal(program)
            .unwrap_or_else(|error| panic!("failed to legalize {case}: {error:?}"));

        assert_eq!(legalized.selected_target(), session.selected_target());
        assert!(!legalized.backend_legal_lir().functions.is_empty());
        legalized
            .backend_legal_lir()
            .validate_for_target(session.selected_target())
            .unwrap_or_else(|error| panic!("invalid retained authority for {case}: {error:#}"));
    }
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
