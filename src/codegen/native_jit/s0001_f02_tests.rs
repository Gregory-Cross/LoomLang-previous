//! New S0001-F02 native-only admission regressions. Proposed until executed.
use crate::codegen::native_jit::{self, ExecutionOutcome, NativeJitError, NativeScalar};
use crate::compiler::lowering_plan::PassingMode;
use crate::compiler::representation_classifier::{
    MaterializedSumLayout, SumOwnershipProfile, SumTagLayout, VariantOwnershipProfile,
    VariantRegionLayout,
};
use crate::compiler::storage_legalizer::legalize_storage;
use crate::compiler::target_layout::fingerprint_layout;
use crate::lir::backend_legal::{BackendLegalLirModule, BackendTerminator};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::LirFunction;
use crate::lir::ids::{LirFunctionId, MaterializedSumLayoutId};
use crate::lir::inst::{Instruction, SumVariant, SwitchArm, Terminator};
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::module::{LirModule, OwnershipClass, Representation, RepresentationKind};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature, LirType,
    ParameterOwnership, ResultOwnership,
};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, StructureId};
use smallvec::smallvec;

fn scalar(module: &mut LirModule, ty: LirType) -> crate::compiler::lowering_plan::RepresentationId {
    if ty == LirType::I64 {
        return module.representations.builtins.machine_i64;
    }
    let mut table = module.representations.to_builder();
    let id = if ty == LirType::I8 {
        table
            .ensure_sum_tag(module.selected_target.layout())
            .unwrap()
    } else {
        let layout = module.selected_target.layout().scalar(&ty).unwrap();
        table.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: smallvec![ty],
            aggregate: None,
            size: layout.size,
            alignment: layout.alignment,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::Trivial,
        })
    };
    module.representations = table.freeze().unwrap();
    id
}

fn unit_sum(module: &mut LirModule) -> MaterializedSumLayoutId {
    let tag = scalar(module, LirType::I8);
    let empty = module.representations.builtins.zero_sized;
    let region = || VariantRegionLayout {
        representation: empty,
        base_offset: 1,
        size: 0,
        alignment: 1,
        memory: Vec::new(),
        component_range: 1..1,
        owned_components: Box::new([]),
    };
    let layout = MaterializedSumLayout {
        representation: tag,
        tag: SumTagLayout {
            ty: LirType::I8,
            representation: tag,
            offset: 0,
            left: 0,
            right: 1,
        },
        variant_regions: smallvec![region(), region()],
        ownership: SumOwnershipProfile {
            left: VariantOwnershipProfile {
                managed_components: Box::new([]),
            },
            right: VariantOwnershipProfile {
                managed_components: Box::new([]),
            },
        },
        size: 1,
        alignment: 1,
        target: fingerprint_layout(module.selected_target.layout()),
    };
    layout
        .validate(
            &module.representations.entries,
            module.selected_target.layout(),
        )
        .unwrap();
    module.materialized_sum_layouts.push(layout)
}

// I8 uses the actual ConstructSum(Unit+Unit) producer from D's counterexample.
// I32 is a raw-LIR parameter: its public scalar host decoder is not exercised.
fn fixture(
    ty: LirType,
    right: bool,
    labels: &[u64],
) -> (LirModule, LirFunctionId, Vec<RuntimeValue>) {
    let mut module = LirModule::new();
    let representation = scalar(&mut module, ty);
    let sum = (ty == LirType::I8).then(|| unit_sum(&mut module));
    let i64_representation = module.representations.builtins.machine_i64;
    let provenance = SourceAnchor::Synthetic;
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "s0001_f02".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: if ty == LirType::I32 {
                smallvec![AbiParameter {
                    ty,
                    representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial
                }]
            } else {
                smallvec![]
            },
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_representation,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        provenance.clone(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let tag = if let Some(layout) = sum {
        builder.append_instruction(
            entry,
            Instruction::ConstructSum {
                layout,
                variant: if right {
                    SumVariant::Right
                } else {
                    SumVariant::Left
                },
                payload: smallvec![],
            },
            &[representation],
            &[ty],
            provenance.clone(),
        )[0]
    } else if ty == LirType::I32 {
        builder.append_block_parameter(entry, representation, ty, provenance.clone())
    } else {
        builder.append_instruction(
            entry,
            Instruction::IConst { value: 0 },
            &[representation],
            &[ty],
            provenance.clone(),
        )[0]
    };
    let mut targets = Vec::new();
    for value in [7, 11].into_iter().take(labels.len()).chain([13]) {
        let block = builder.create_block();
        let result = builder.append_instruction(
            block,
            Instruction::IConst { value },
            &[i64_representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                block,
                Terminator::Return {
                    values: smallvec![result],
                },
                provenance.clone(),
            )
            .unwrap();
        targets.push(block);
    }
    builder
        .terminate(
            entry,
            Terminator::Switch {
                discriminant: tag,
                arms: labels
                    .iter()
                    .enumerate()
                    .map(|(i, label)| SwitchArm {
                        value: *label,
                        target: targets[i],
                        args: smallvec![],
                    })
                    .collect(),
                default_target: targets[labels.len()],
                default_args: smallvec![],
            },
            provenance,
        )
        .unwrap();
    builder.finish().unwrap();
    let id = module.functions.push(function);
    let arguments = if ty == LirType::I32 {
        vec![RuntimeValue::I64(0)]
    } else {
        vec![]
    };
    (module, id, arguments)
}

fn legal(module: LirModule) -> BackendLegalLirModule {
    let target = module.selected_target.clone();
    legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap()
}

fn native_refusal(ty: LirType, right: bool, labels: &[u64], diagnostic: &str) {
    refusal_with_arm_order(ty, right, labels, false, diagnostic);
}

fn refusal_with_arm_order(
    ty: LirType,
    right: bool,
    labels: &[u64],
    reorder: bool,
    diagnostic: &str,
) {
    let (mut module, entry, arguments) = fixture(ty, right, labels);
    if reorder {
        let block = module.functions[entry].entry_block.unwrap();
        let Terminator::Switch { arms, .. } = &mut module.functions[entry].blocks[block]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            panic!("fixture must switch")
        };
        arms.swap(0, 1);
    }
    let selected_block = module.functions[entry].entry_block.unwrap();
    let Terminator::Switch {
        arms: actual_arms, ..
    } = &module.functions[entry].blocks[selected_block]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        panic!("fixture must switch")
    };
    let actual_labels: Vec<_> = actual_arms.iter().map(|arm| arm.value).collect();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let reference = interpreter.call(entry, &arguments).unwrap();
    interpreter.finish().unwrap();
    drop(interpreter);
    println!(
        "I44_REFERENCE {}",
        serde_json::json!({"type":format!("{ty:?}"),"labels":actual_labels,"recipe_labels":labels,"whole_arms_reordered":reorder,"result":format!("{reference:?}")})
    );
    let compiled = native_jit::compile(legal(module));
    match compiled {
        Ok(artifact) => {
            let observed = if ty == LirType::I32 {
                "compiled; I32 host invocation not attempted".to_owned()
            } else {
                format!("{:?}", artifact.invoke(entry, &[]).unwrap())
            };
            println!(
                "I44_UNEXPECTED_NATIVE {}",
                serde_json::json!({"result":observed})
            );
            panic!(
                "S0001-F02 native preflight accepted out-of-domain label; expected {diagnostic}"
            );
        }
        Err(error) => {
            println!(
                "I44_REFUSAL {}",
                serde_json::json!({"diagnostic":error.to_string()})
            );
            assert!(
                matches!(error, NativeJitError::InvalidControlFlow(_)),
                "wrong native refusal class: {error}"
            );
            assert!(
                error.to_string().contains(diagnostic),
                "wrong native refusal: {error}"
            );
        }
    }
}

fn control(ty: LirType, right: bool, labels: &[u64], expected: i64) {
    let (module, entry, arguments) = fixture(ty, right, labels);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let reference = interpreter.call(entry, &arguments).unwrap();
    interpreter.finish().unwrap();
    drop(interpreter);
    assert!(matches!(reference.as_slice(), [RuntimeValue::I64(value)] if *value == expected));
    let artifact = native_jit::compile(legal(module)).unwrap();
    if ty == LirType::I32 {
        assert!(!artifact.clif(entry).unwrap().is_empty());
    } else {
        assert_eq!(
            artifact.invoke(entry, &[]).unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)])
        );
    }
    println!(
        "I44_CONTROL {}",
        serde_json::json!({"type":format!("{ty:?}"),"labels":labels,"expected":expected,"native_invoked":ty!=LirType::I32})
    );
}

#[test]
fn i44_i8_label_256_d_counterexample_is_refused() {
    native_refusal(
        LirType::I8,
        false,
        &[256, 0],
        "switch tag 256 is outside the unsigned I8 domain 0..=255",
    );
}

#[test]
fn i44_i8_label_257_cannot_alias_right_tag() {
    native_refusal(
        LirType::I8,
        true,
        &[257, 1],
        "switch tag 257 is outside the unsigned I8 domain 0..=255",
    );
}

#[test]
fn i44_i8_reordered_collision_is_still_refused() {
    refusal_with_arm_order(
        LirType::I8,
        false,
        &[256, 0],
        true,
        "switch tag 256 is outside the unsigned I8 domain 0..=255",
    );
}

#[test]
fn i44_i8_label_255_is_in_domain() {
    control(LirType::I8, false, &[255], 13);
}

#[test]
fn i44_valid_sum_tags_zero_and_one_are_unchanged() {
    control(LirType::I8, false, &[0, 1], 7);
    control(LirType::I8, true, &[0, 1], 11);
}

#[test]
fn i44_i32_label_two_to_32_is_refused() {
    native_refusal(
        LirType::I32,
        false,
        &[1_u64 << 32, 0],
        "switch tag 4294967296 is outside the unsigned I32 domain 0..=4294967295",
    );
}

#[test]
fn i44_i32_unsigned_maximum_is_in_domain() {
    control(LirType::I32, false, &[u64::from(u32::MAX)], 13);
}

#[test]
fn i44_i64_label_two_to_32_is_unchanged() {
    control(LirType::I64, false, &[1_u64 << 32, 0], 11);
}

#[test]
fn i44_i64_maximum_is_in_domain() {
    control(LirType::I64, false, &[i64::MAX as u64], 13);
}

#[test]
fn i44_existing_above_i64_refusal_is_preserved() {
    native_refusal(
        LirType::I64,
        false,
        &[1_u64 << 63],
        "switch tag exceeds i64",
    );
}

#[test]
fn i44_above_i64_is_refused_before_emission() {
    let (module, _, _) = fixture(LirType::I64, false, &[1_u64 << 63]);
    let error = super::validate(&legal(module))
        .expect_err("above-i64 tag must fail preflight before JIT allocation");
    assert!(error.to_string().contains("switch tag exceeds i64"));
}

#[test]
fn i44_duplicate_in_domain_label_is_still_refused() {
    native_refusal(LirType::I8, false, &[255, 255], "duplicate switch tag 255");
}

#[test]
fn i44_domain_check_precedes_out_of_domain_duplicate_check() {
    native_refusal(
        LirType::I8,
        false,
        &[256, 256],
        "switch tag 256 is outside the unsigned I8 domain 0..=255",
    );
}

// A genuine generated drop-glue fixture is appended from the bound emitter's
// public-construction recipe, not by changing a function origin or bypassing
// ownership validation. The negative mutates only the sealed backend arm and
// tests preflight directly; public compilation has separate custody checks.

#[test]
fn i44_sum_drop_glue_uses_the_same_domain_preflight() {
    let (mut module, glue) = sum_drop_fixture();
    let entry = module.functions[glue].entry_block.unwrap();
    let BackendTerminator::Switch { arms, .. } = module.functions[glue].blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
    else {
        panic!("drop glue must switch")
    };
    arms[0].value = 256;
    let error =
        super::validate(&module).expect_err("sum drop preflight must reject an I8 label256");
    assert!(
        error
            .to_string()
            .contains("switch tag 256 is outside the unsigned I8 domain 0..=255"),
        "wrong refusal: {error}"
    );
}

#[test]
fn i44_valid_sum_drop_glue_still_compiles() {
    let (module, glue) = sum_drop_fixture();
    let artifact = native_jit::compile(module).unwrap();
    assert!(artifact.audit(glue).unwrap().verified);
}

fn sum_drop_fixture() -> (BackendLegalLirModule, LirFunctionId) {
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature,
        LirType, ParameterOwnership, ResultOwnership,
    };
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

    let mut structures = StructureGraph::new();
    let closure = structures.nodes.push(ConcreteStructure::Closure);
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![closure, i64_structure],
    });
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let mut module = MonoCatModule::new(graph);
    module.definitions.push(MonoCatDefinition {
        name: "callable_sum_drop_glue".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 0,
        root,
        signature: Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: sum_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let callable = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    let callable_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(callable));
    let sum_object =
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                callable_object,
                i64_object,
            ]));
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: sum_object,
        target: sum_object,
    });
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
    let monomorphized = crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    );
    let erased =
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .unwrap();
    let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized = crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
        materialized,
        crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    let signed =
        crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .unwrap();
    let classified = RepresentationClassifier::classify(signed).unwrap();

    let mut lir = crate::lir::LirModule::with_selected_target(classified.selected_target().clone());
    lir.representations = classified.representations().clone();
    lir.callable_signatures = classified.module().callable_signatures.clone();
    lir.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    lir.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    lir.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let callable_abi = lir.abi_signatures.push(AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: lir.representations.builtins.borrowed_environment,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: lir.representations.builtins.machine_i64,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::I64,
            representation: lir.representations.builtins.machine_i64,
            ownership: ResultOwnership::Trivial,
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    });
    lir.callable_signatures
        .resolve(callable, callable_abi)
        .unwrap();
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut lir).unwrap();
    let (layout, _) = lir
        .materialized_sum_layouts
        .iter()
        .find(|(_, layout)| !layout.ownership.left.managed_components.is_empty())
        .unwrap();
    let glue = lir.sum_drop_glue_by_layout[layout].unwrap();
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    (legal, glue)
}
