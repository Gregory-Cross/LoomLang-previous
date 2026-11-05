// PROPOSED: F0193 own real-interpreter promotion boundary controls.
// SOURCE: minimal graph/capture route adapted from native_jit.rs:97-149,952-1272.
// Test-only hand-authored MonoCat input, production classification/SSA lowering;
// no production EffectAudit/UsageLinearity or native-engine qualification.
use super::{emit, freeze_lir};
use crate as Loom;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::representation_classifier::RepresentationClassifier;
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::BlockOrigin;
use crate::lir::ids::LirFunctionId;
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
use crate::lir::module::LirModule;
use crate::lir::provenance::{
    CfgEdgeId, EdgeOwnershipAction, OwnershipAtomSource, OwnershipPhiIncoming,
};
use crate::lir::types::{ConcreteMorphismSignature, LirType};
use crate::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention, SemanticObject};
use crate::pcg::ids::{BoundId, DefId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use smallvec::{SmallVec, smallvec};

struct Fixture {
    module: LirModule,
    factory: LirFunctionId,
    selector_factory: LirFunctionId,
    same_factory: LirFunctionId,
    selector: LirFunctionId,
    same_selector: LirFunctionId,
    pair_representation: RepresentationId,
}

fn lower_fixture(
    mut module: MonoCatModule,
    structures: StructureGraph,
    pair: StructureId,
) -> (LirModule, RepresentationId) {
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
    let pair = classified.structure_representations()[pair].expect("pair representation");
    (SSALowerer::lower(classified).unwrap(), pair)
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

fn fixture() -> Fixture {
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

    let (module, pair_representation) = lower_fixture(module, structures, closure_and_closure);
    let find = |definition: DefId| {
        let matches: Vec<_> = module
            .functions
            .iter()
            .filter_map(|(id, f)| (f.source_def_id() == Some(definition)).then_some(id))
            .collect();
        assert_eq!(
            matches.len(),
            1,
            "exact source definition must have one LIR function"
        );
        matches[0]
    };
    let factory = find(factory_definition);
    let selector_factory = find(selector_factory_definition);
    let same_factory = find(same_selector_factory_definition);
    let selector = find(selector_helper);
    let same_selector = find(same_selector_helper);
    Fixture {
        module,
        factory,
        selector_factory,
        same_factory,
        selector,
        same_selector,
        pair_representation,
    }
}

// Add a real independently owned token at each source predecessor, transport
// it alongside the selected callable and release it at the join. All source
// signatures/targets/representations and promotion opcodes stay authoritative.
fn add_live_owner(fixture: &mut Fixture, same: bool) {
    let function_id = if same {
        fixture.same_selector
    } else {
        fixture.selector
    };
    let function = &mut fixture.module.functions[function_id];
    let joins: Vec<_> = function
        .blocks
        .iter()
        .filter_map(|(id, b)| {
            (b.origin == BlockOrigin::Semantic
                && b.params.len() == 1
                && function.values[b.params[0]].lir_type == LirType::EnvironmentRef)
                .then_some(id)
        })
        .collect();
    // Promotion blocks have OwnershipTrampoline origin and are excluded.
    assert_eq!(
        joins.len(),
        1,
        "fixture must have exactly one selected-callable join"
    );
    let join = joins[0];
    let env_rep = function.values[function.blocks[join].params[0]].representation;
    let sources: Vec<_>=function.blocks.iter().filter_map(|(id,b)| {
        if !matches!(b.origin,BlockOrigin::Semantic) {return None;}
        let Terminator::Jump {target,args}= &b.terminator.as_ref()?.operation else {return None;};
        let reaches=*target==join || matches!(function.blocks[*target].origin,BlockOrigin::OwnershipTrampoline {destination,..} if destination==join);
        reaches.then_some((id,*target,args.clone()))
    }).collect();
    assert_eq!(sources.len(), 2);
    let mut incoming: SmallVec<[OwnershipPhiIncoming; 2]> = SmallVec::new();
    let mut edges = Vec::new();
    for (source, physical, args) in sources {
        assert_eq!(
            args.len(),
            1,
            "this fixture binds one EnvironmentRef callable component"
        );
        let borrowed = args[0];
        let borrowed_atom = function.values[borrowed].ownership_atom.expand().unwrap();
        let owned = {
            let mut builder = LirFunctionBuilder::new(function);
            builder.append_instruction(
                source,
                Instruction::Retain { value: borrowed },
                &[env_rep],
                &[LirType::EnvironmentRef],
                SourceAnchor::Synthetic,
            )[0]
        };
        let atom = function
            .ownership_provenance
            .create_owned_atom(env_rep, OwnershipAtomSource::Retain);
        function.values[owned].ownership_atom = Some(atom).into();
        function
            .ownership_provenance
            .record_bundle(smallvec![owned], env_rep, Some(atom));
        let forwarding = if physical != join {
            let ownership = function.values[owned].ownership;
            let origin = function.values[owned].environment_origin;
            let value = {
                let mut builder = LirFunctionBuilder::new(function);
                builder.append_block_parameter(
                    physical,
                    env_rep,
                    LirType::EnvironmentRef,
                    SourceAnchor::Synthetic,
                )
            };
            function.values[value].ownership = ownership;
            function.values[value].ownership_atom = Some(atom).into();
            function.values[value].environment_origin = origin;
            let Terminator::Jump { args, .. } = &mut function.blocks[physical]
                .terminator
                .as_mut()
                .unwrap()
                .operation
            else {
                panic!("forwarding Jump")
            };
            args.push(value);
            value
        } else {
            owned
        };
        let Terminator::Jump { args: actual, .. } = &mut function.blocks[source]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            panic!("predecessor Jump")
        };
        actual.push(owned);
        let bundle = function
            .ownership_provenance
            .record_bundle_with_field_atoms(
                smallvec![borrowed, owned],
                fixture.pair_representation,
                Some(borrowed_atom),
                smallvec![Some(borrowed_atom).into(), Some(atom).into()],
            );
        let edge = CfgEdgeId {
            source,
            successor_ordinal: 0,
        };
        if let Some(plan) = function
            .ownership_provenance
            .edge_plans
            .iter_mut()
            .find(|p| p.edge == edge)
        {
            for action in &mut plan.actions {
                if let EdgeOwnershipAction::PromoteBorrowToOwned { source_bundle, .. } = action {
                    *source_bundle = bundle;
                }
            }
        }
        incoming.push(OwnershipPhiIncoming { edge, atom });
        edges.push((edge, atom, forwarding));
    }
    let phi = function
        .ownership_provenance
        .create_owned_phi(env_rep, incoming);
    let ownership = function.values[edges[0].2].ownership;
    let origin = function.values[edges[0].2].environment_origin;
    let parameter = {
        let mut builder = LirFunctionBuilder::new(function);
        builder.append_block_parameter(
            join,
            env_rep,
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        )
    };
    function.values[parameter].ownership = ownership;
    function.values[parameter].ownership_atom = Some(phi).into();
    function.values[parameter].environment_origin = origin;
    function
        .ownership_provenance
        .record_bundle(smallvec![parameter], env_rep, Some(phi));
    for (edge, atom, _) in edges {
        function
            .ownership_provenance
            .record_edge_action(
                edge,
                join,
                EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: atom,
                    result_phi: phi,
                    destination_parameter: 1,
                },
            )
            .unwrap();
    }
    LirFunctionBuilder::new(function).append_instruction(
        join,
        Instruction::Release { value: parameter },
        &[],
        &[],
        SourceAnchor::Synthetic,
    );
}

fn root_state(i: &Interpreter<'_>, roots: &[RuntimeValue]) -> serde_json::Value {
    let s = i.ownership_summary();
    serde_json::json!({"steps":i.p0_s1_entry_state_for_test().0,"depth":i.p0_s1_entry_state_for_test().2,
        "live_heap":s.live_heap_objects,"live_roots":s.live_root_tokens,"allocations":s.total_allocations,"destructions":s.total_destructions,
        "roots":roots.iter().map(|v|{let RuntimeValue::Environment(h)=v else {panic!("root environment")};
            serde_json::json!({"handle":format!("{h:?}"),"live_root":i.is_live_root(v),"alive":i.heap.environments[*h].alive,"strong":i.heap.environments[*h].strong_count})}).collect::<Vec<_>>(),
        "events":format!("{:?}",i.ownership_events)})
}

fn setup(i: &mut Interpreter<'_>, f: &Fixture, same: bool) -> (Vec<RuntimeValue>, LirFunctionId) {
    let left = i
        .call(f.factory, &[RuntimeValue::I64(5)])
        .expect("left factory")[0]
        .clone();
    let right = i
        .call(f.factory, &[RuntimeValue::I64(10)])
        .expect("right factory")[0]
        .clone();
    let factory = if same {
        f.same_factory
    } else {
        f.selector_factory
    };
    let args = if same {
        vec![left.clone()]
    } else {
        vec![left.clone(), right.clone()]
    };
    assert_eq!(
        f.module.functions[factory].abi_signature.params.len(),
        args.len()
    );
    let selected = i.call(factory, &args).expect("selector factory")[0].clone();
    let RuntimeValue::Environment(h) = selected else {
        panic!("selector root")
    };
    let RuntimeValue::Function(code) = i.heap.environments[h].captures[0] else {
        panic!("selector code")
    };
    assert_eq!(code, if same { f.same_selector } else { f.selector });
    let roots = vec![selected, left, right];
    for v in &roots {
        assert!(i.is_live_root(v));
    }
    assert_eq!(i.ownership_summary().live_heap_objects, 3);
    assert_eq!(i.ownership_summary().live_root_tokens, 3);
    (roots, code)
}

fn release(i: &mut Interpreter<'_>, roots: &[RuntimeValue]) {
    for value in roots {
        i.release_root(value)
            .expect("lawful original host root release");
    }
}

// Real physical prefix from the frozen CFG; before these cuts there is no call.
fn cuts(f: &Fixture, function: LirFunctionId, condition: i64, same: bool) -> Vec<(u64, String)> {
    let function = &f.module.functions[function];
    let entry = function.entry_block.unwrap();
    let Terminator::Branch {
        then_target,
        else_target,
        ..
    } = function.blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        panic!("conditional entry")
    };
    let source = if condition == 0 {
        then_target
    } else {
        else_target
    };
    let Terminator::Jump { target, .. } = function.blocks[source]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        panic!("source Jump")
    };
    for block in [entry, source] {
        for &instruction in &function.blocks[block].instructions {
            assert!(!matches!(
                function.instructions[instruction].operation,
                Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
            ));
        }
    }
    let mut prefix = (function.blocks[entry].instructions.len()
        + 1
        + function.blocks[source].instructions.len()) as u64;
    let mut result = vec![(prefix, format!("source_jump_before:{source:?}"))];
    prefix += 1;
    if !same {
        assert!(matches!(
            function.blocks[target].origin,
            BlockOrigin::OwnershipTrampoline { .. }
        ));
        for &instruction in &function.blocks[target].instructions {
            assert!(matches!(
                function.instructions[instruction].operation,
                Instruction::Retain { .. }
            ));
            result.push((
                prefix,
                format!("trampoline_retain_before:{target:?}:{instruction:?}"),
            ));
            prefix += 1;
        }
        result.push((prefix, format!("trampoline_jump_before:{target:?}")));
        prefix += 1;
    } else {
        assert!(!matches!(
            function.blocks[target].origin,
            BlockOrigin::OwnershipTrampoline { .. }
        ));
    }
    result.push((prefix, "forwarding_jump_after:join_input".into()));
    result
}

fn run(same: bool, unrelated_owner: bool) {
    let mut f = fixture();
    if unrelated_owner {
        add_live_owner(&mut f, same);
    }
    let fid = if same { f.same_selector } else { f.selector };
    let report = crate::lir::validator::LirValidator::validate_with_report(&f.module)
        .expect("full real LIR validation");
    freeze_lir(&f.module);
    let function = &f.module.functions[fid];
    let trampoline_count = function
        .blocks
        .values()
        .filter(|b| matches!(b.origin, BlockOrigin::OwnershipTrampoline { .. }))
        .count();
    assert_eq!(trampoline_count, if same { 0 } else { 2 });
    let regions: std::collections::HashSet<_> = function
        .ownership_provenance
        .edge_plans
        .iter()
        .flat_map(|p| p.actions.iter())
        .filter_map(|a| {
            if let EdgeOwnershipAction::PromoteBorrowToOwned { source_region, .. } = a {
                Some(*source_region)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(regions.len(), if same { 0 } else { 2 });
    let expected: usize = function
        .blocks
        .values()
        .map(|b| b.instructions.len() + 1)
        .sum();
    let actual = report.function(fid).unwrap().pre_execution_sites().len();
    emit(
        "promotion_fixture",
        "FROZEN",
        serde_json::json!({"same_region":same,"unrelated_owner":unrelated_owner,"function":format!("{fid:?}"),
        "expected_physical_sites":expected,"actual_rows":actual,"atoms":format!("{:#?}",function.ownership_provenance.atoms),
        "regions":format!("{:#?}",function.ownership_provenance.regions),"phis":format!("{:#?}",function.ownership_provenance.phis),"edge_plans":format!("{:#?}",function.ownership_provenance.edge_plans),
        "non_pre_reports":format!("{:?}|{:?}|{:?}",report.function(fid).unwrap().failure_sites(),report.function(fid).unwrap().normal_terminals(),report.function(fid).unwrap().exceptional_terminals())}),
    );
    let mut all_ok = actual == expected;
    for condition in [0, 1] {
        let mut normal = Interpreter::validate(&f.module).unwrap();
        let (roots, code) = setup(&mut normal, &f, same);
        let setup_steps = normal.p0_s1_entry_state_for_test().0;
        let original = root_state(&normal, &roots);
        let answer = normal
            .call(
                code,
                &[
                    roots[0].clone(),
                    RuntimeValue::I64(condition),
                    RuntimeValue::I64(3),
                ],
            )
            .expect("normal selector");
        assert_eq!(
            answer.as_slice(),
            &[RuntimeValue::I64(if same || condition == 0 {
                8
            } else {
                13
            })]
        );
        let post = root_state(&normal, &roots);
        assert_eq!(original["roots"], post["roots"]);
        release(&mut normal, &roots);
        normal.finish().expect("normal terminal closes");
        emit(
            "promotion_normal",
            "PASS",
            serde_json::json!({"condition":condition,"setup_steps":setup_steps,"before":original,"after":post,"final":root_state(&normal,&roots)}),
        );
        let points = cuts(&f, fid, condition, same);
        emit(
            "physical_prefix",
            "FROZEN",
            serde_json::json!({"condition":condition,"setup_steps":setup_steps,"cuts":points}),
        );
        for (prefix, site) in points {
            let fuel = setup_steps + prefix;
            let mut i = Interpreter::validate_with_limits(
                &f.module,
                InterpreterLimits {
                    max_steps: fuel,
                    max_call_depth: 64,
                },
            )
            .unwrap();
            let (roots, code) = setup(&mut i, &f, same);
            assert_eq!(i.p0_s1_entry_state_for_test().0, setup_steps);
            let before = root_state(&i, &roots);
            let outcome = i.call(
                code,
                &[
                    roots[0].clone(),
                    RuntimeValue::I64(condition),
                    RuntimeValue::I64(3),
                ],
            );
            let error = match outcome {
                Err(error) => error,
                Ok(value) => panic!("fuel returned {value:?}"),
            };
            let after = root_state(&i, &roots);
            let exact_error =
                error == format!("InterpreterStepLimit: maximum step count {fuel} exceeded");
            let preserved = before["roots"] == after["roots"];
            release(&mut i, &roots);
            let final_state = root_state(&i, &roots);
            let finish = i.finish();
            let closed = finish.is_ok()
                && i.ownership_summary().live_heap_objects == 0
                && i.ownership_summary().live_root_tokens == 0;
            let counter =
                i.p0_s1_entry_state_for_test().0 == fuel && i.p0_s1_entry_state_for_test().2 == 0;
            emit(
                "promotion_cut",
                "OBSERVED",
                serde_json::json!({"condition":condition,"site":site,"fuel":fuel,"body_prefix":prefix,"error":error,"exact_error":exact_error,"counter_ok":counter,"borrowed_roots_preserved":preserved,"closed":closed,"before":before,"after":after,"final":final_state,"finish":format!("{finish:?}")}),
            );
            all_ok &= exact_error && preserved && closed && counter;
        }
    }
    assert!(
        all_ok,
        "promotion row/stop/root/cleanup regression; see all observed cuts"
    );
}

#[test]
fn l5_01_production_trampoline_cuts() {
    run(false, false);
}
#[test]
fn l5_01_trampoline_with_live_owner_cuts() {
    run(false, true);
}
#[test]
fn l5_01_same_region_no_promotion() {
    run(true, true);
}
