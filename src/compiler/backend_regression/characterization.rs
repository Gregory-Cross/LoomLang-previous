use Loom::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use Loom::compiler::monomorphization::Monomorphizer;
use Loom::pcg::arena::{CatGraph, MonoCatGraph, SourceAnchor};
use Loom::pcg::cat_node::CatNode;
use Loom::pcg::ids::{BoundId, CatId, EvidenceId};
use Loom::pcg::module::{DefinitionKind, MonoCatModule};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::StructureGraph;

fn add(graph: &mut CatGraph, node: CatNode) -> CatId {
    graph.add_node(node, SourceAnchor::default())
}

#[test]
fn surviving_static_evidence_is_currently_rejected_at_explicit_erasure_boundary() {
    let mut graph = MonoCatGraph::new();
    graph.add_node(
        MonoCatNode::CatEvidenceOperation {
            evidence: EvidenceId::from_u32(0),
            operation: 0,
        },
        SourceAnchor::Synthetic,
    );

    let result = EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
        MonoCatModule::new(graph),
        StructureGraph::new(),
    ));
    assert!(result.is_err());
}

#[test]
fn raw_empty_module_must_cross_each_implemented_phase_boundary() {
    let module = MonoCatModule::new(MonoCatGraph::new());
    let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new());
    let erased = EvidenceErasedMonoCatProgram::validate(monomorphized).unwrap();
    let typed = Loom::compiler::semantic_signature::derive(erased).unwrap();
    let materialized =
        Loom::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let selected_target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    let optimized = Loom::compiler::categorical_egraph::optimize_categorical_module_for_target(
        materialized,
        selected_target.clone(),
        &Loom::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        optimized.optimization_reports().disposition(),
        Loom::compiler::categorical_egraph::EGraphOptimizationDisposition::DisabledPassThrough
    );
    let signed =
        Loom::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .unwrap();
    assert_eq!(signed.selected_target(), &selected_target);
    let lowerable =
        Loom::compiler::representation_classifier::RepresentationClassifier::classify(signed)
            .unwrap();
    assert_eq!(lowerable.selected_target(), &selected_target);
    assert_eq!(
        lowerable.optimization_reports().disposition(),
        Loom::compiler::categorical_egraph::EGraphOptimizationDisposition::DisabledPassThrough
    );
}

#[test]
fn monomorphization_currently_materializes_curry_uncurry_and_fix_helpers() {
    let mut graph = CatGraph::new();
    let body = add(&mut graph, CatNode::Identity);
    let curry = add(
        &mut graph,
        CatNode::Curry {
            func: body,
            captures: smallvec::smallvec![BoundId::from_u32(7)],
        },
    );
    let uncurry = add(&mut graph, CatNode::Uncurry { func: body });
    let fix = add(&mut graph, CatNode::Fix { func: body });
    for (name, root) in [("curry", curry), ("uncurry", uncurry), ("fix", fix)] {
        graph.names[root] = name.into();
        graph.mark_as_root(root);
    }

    let program = Monomorphizer::new()
        .monomorphize(&graph, StructureGraph::new())
        .unwrap();
    let module = program.module();

    let helper_count = module
        .definitions
        .iter()
        .filter(|(_, definition)| definition.kind == DefinitionKind::Closure)
        .count();
    assert_eq!(helper_count, 3);
    assert!(
        module
            .definitions
            .values()
            .all(|definition| definition.signature.is_none())
    );
    assert!(module.graph.nodes.values().any(|node| matches!(
        node,
        MonoCatNode::CatCurry { captures, .. }
            if captures.as_slice() == [BoundId::from_u32(7)]
    )));
    assert!(
        module
            .graph
            .nodes
            .values()
            .any(|node| matches!(node, MonoCatNode::CatUncurry { .. }))
    );
    assert!(
        module
            .graph
            .nodes
            .values()
            .any(|node| matches!(node, MonoCatNode::CatFix { .. }))
    );
}

#[test]
fn dynamic_eval_current_closure_and_iterate_shapes_survive_monomorphization() {
    let mut graph = CatGraph::new();
    let closure = add(&mut graph, CatNode::Constant("callable".into()));
    let argument = add(&mut graph, CatNode::Constant("argument".into()));
    let eval = add(
        &mut graph,
        CatNode::Eval {
            closure,
            arguments: smallvec::smallvec![argument],
        },
    );
    let current = add(&mut graph, CatNode::CurrentClosure);
    let step = body_identity(&mut graph);
    let iterate = add(
        &mut graph,
        CatNode::Iterate {
            step,
            capture_components: 1,
            state_components: 2,
        },
    );
    for (name, root) in [("eval", eval), ("current", current), ("iterate", iterate)] {
        graph.names[root] = name.into();
        graph.mark_as_root(root);
    }

    let program = Monomorphizer::new()
        .monomorphize(&graph, StructureGraph::new())
        .unwrap();
    let module = program.module();
    assert!(module.graph.nodes.values().any(|node| matches!(
        node,
        MonoCatNode::CatEval { arguments, .. } if arguments.len() == 1
    )));
    assert!(
        module
            .graph
            .nodes
            .values()
            .any(|node| matches!(node, MonoCatNode::CatCurrentClosure))
    );
    assert!(module.graph.nodes.values().any(|node| matches!(
        node,
        MonoCatNode::CatIterate {
            capture_components: 1,
            ..
        }
    )));
}

fn body_identity(graph: &mut CatGraph) -> CatId {
    add(graph, CatNode::Identity)
}

#[test]
fn fanout_currently_preserves_left_then_right_graph_order_without_effect_metadata() {
    let mut graph = CatGraph::new();
    let left = add(
        &mut graph,
        CatNode::Primitive {
            name: "div".into(),
            arity: 2,
        },
    );
    let right = add(
        &mut graph,
        CatNode::Primitive {
            name: "mod".into(),
            arity: 2,
        },
    );
    let fanout = add(&mut graph, CatNode::Fanout { left, right });
    graph.names[fanout] = "ordered_fanout".into();
    graph.mark_as_root(fanout);

    let program = Monomorphizer::new()
        .monomorphize(&graph, StructureGraph::new())
        .unwrap();
    let module = program.module();
    let root = module
        .definitions
        .iter()
        .find(|(_, definition)| definition.name == "ordered_fanout")
        .map(|(_, definition)| definition.root)
        .unwrap();
    let MonoCatNode::CatFanout { left, right } = module.graph.nodes[root] else {
        panic!("fanout shape changed during monomorphization")
    };
    assert!(matches!(
        module.graph.nodes[left],
        MonoCatNode::CatPrimitive {
            primitive: Loom::pcg::primitive::PrimitiveId::I64DivChecked,
            ..
        }
    ));
    assert!(matches!(
        module.graph.nodes[right],
        MonoCatNode::CatPrimitive {
            primitive: Loom::pcg::primitive::PrimitiveId::I64ModChecked,
            ..
        }
    ));
}

#[test]
fn same_block_use_before_definition_is_rejected_at_public_lir_boundary() {
    use Loom::compiler::lowering_plan::RepresentationId;
    use Loom::lir::function::{LirBlock, LirFunction, ValueData, ValueDefinition, ValueOwnership};
    use Loom::lir::inst::{Instruction, InstructionData, Terminator, TerminatorData};
    use Loom::lir::module::LirModule;
    use Loom::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
    use Loom::lir::validator::{LirStructuralError, LirUseSite, LirValidator};
    use Loom::pcg::ids::{DefId, StructureId};

    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "same_block_ordering".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::SmallVec::new(),
            returns: smallvec::SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut block = LirBlock::new();
    block.terminator = Some(TerminatorData {
        operation: Terminator::Return {
            values: smallvec::SmallVec::new(),
        },
        provenance: SourceAnchor::default(),
    });
    let entry = function.blocks.push(block);
    function.entry_block = Some(entry);
    let use_instruction = function.instructions.push(InstructionData {
        operation: Instruction::IConst { value: 0 },
        results: smallvec::SmallVec::new(),
        provenance: SourceAnchor::default(),
    });
    let definition_instruction = function.instructions.push(InstructionData {
        operation: Instruction::IConst { value: 1 },
        results: smallvec::SmallVec::new(),
        provenance: SourceAnchor::default(),
    });
    let defined_late = function.values.push(ValueData {
        representation: RepresentationId::from_u32(1),
        lir_type: LirType::I64,
        ownership: ValueOwnership::Trivial,
        ownership_atom: Default::default(),
        environment_origin: None,
        definition: ValueDefinition::InstructionResult {
            instruction: definition_instruction,
            index: 0,
        },
        provenance: SourceAnchor::default(),
    });
    let use_result = function.values.push(ValueData {
        representation: RepresentationId::from_u32(1),
        lir_type: LirType::I64,
        ownership: ValueOwnership::Trivial,
        ownership_atom: Default::default(),
        environment_origin: None,
        definition: ValueDefinition::InstructionResult {
            instruction: use_instruction,
            index: 0,
        },
        provenance: SourceAnchor::default(),
    });
    function.instructions[use_instruction].operation = Instruction::IAddWrapping {
        lhs: defined_late,
        rhs: defined_late,
    };
    function.instructions[use_instruction]
        .results
        .push(use_result);
    function.instructions[definition_instruction]
        .results
        .push(defined_late);
    function.blocks[entry]
        .instructions
        .extend([use_instruction, definition_instruction]);
    let mut module = LirModule::new();
    module.functions.push(function);

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        LirValidator::validate(&module)
    }));
    let error = outcome
        .expect("public LIR validation must not panic")
        .expect_err("use-before-definition must fail closed");
    let structural = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<LirStructuralError>());
    assert!(matches!(
        structural,
        Some(LirStructuralError::UseBeforeDefinition {
            definition_instruction: definition,
            use_site: LirUseSite::InstructionOperand { instruction, .. },
            ..
        }) if *definition == definition_instruction && *instruction == use_instruction
    ));
}

#[test]
fn malformed_return_contract_is_rejected_without_panicking_at_public_lir_boundary() {
    use Loom::compiler::lowering_plan::RepresentationId;
    use Loom::lir::function::{LirBlock, LirFunction};
    use Loom::lir::inst::{Terminator, TerminatorData};
    use Loom::lir::module::LirModule;
    use Loom::lir::types::{
        AbiResult, AbiSignature, ConcreteMorphismSignature, LirType, ResultOwnership,
    };
    use Loom::lir::validator::{LirCallContractError, LirValidator};
    use Loom::pcg::ids::{DefId, StructureId};

    let representation = RepresentationId::from_u32(1);
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "malformed_return_contract".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec::SmallVec::new(),
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut entry = LirBlock::new();
    entry.terminator = Some(TerminatorData {
        operation: Terminator::Return {
            values: smallvec::SmallVec::new(),
        },
        provenance: SourceAnchor::default(),
    });
    function.entry_block = Some(function.blocks.push(entry));

    let mut module = LirModule::new();
    module.functions.push(function);

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        LirValidator::validate(&module)
    }));
    let error = outcome
        .expect("public LIR validation must not panic")
        .expect_err("return ABI mismatch must fail closed");
    assert!(error.chain().any(|cause| matches!(
        cause.downcast_ref::<LirCallContractError>(),
        Some(LirCallContractError::ReturnValueCountMismatch {
            expected: 1,
            actual: 0,
            ..
        })
    )));
}
