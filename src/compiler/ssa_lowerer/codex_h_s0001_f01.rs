//! SOURCE: Ordinary SSA product regressions; no private logical-product profile.
use super::*;
use crate::codegen::native_jit::{self, ExecutionOutcome, NativeScalar};
use crate::compiler::categorical_egraph::{
    CategoricalEGraphConfig, optimize_categorical_module_for_target,
};
use crate::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::MonoCatGraph;
use crate::pcg::module::{MonoCatDefinition, MonoCatModule};
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

fn node(graph: &mut MonoCatGraph, value: MonoCatNode) -> MonoCatId {
    graph.add_node(value, SourceAnchor::default())
}

fn pair(graph: &mut MonoCatGraph, left: MonoCatId, right: MonoCatId) -> MonoCatId {
    node(graph, MonoCatNode::CatFanout { left, right })
}

fn compose(graph: &mut MonoCatGraph, outer: MonoCatId, inner: MonoCatId) -> MonoCatId {
    node(graph, MonoCatNode::CatCompose { outer, inner })
}

fn constants(graph: &mut MonoCatGraph) -> [MonoCatId; 4] {
    [1, 2, 3, 4].map(|v| node(graph, MonoCatNode::CatConstant(v.to_string())))
}

fn structures() -> (
    StructureGraph,
    crate::pcg::ids::StructureId,
    crate::pcg::ids::StructureId,
) {
    let mut structures = StructureGraph::new();
    let unit = structures.nodes.push(ConcreteStructure::Unit);
    let i64 = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    (structures, unit, i64)
}

fn product(
    structures: &mut StructureGraph,
    left: crate::pcg::ids::StructureId,
    right: crate::pcg::ids::StructureId,
) -> crate::pcg::ids::StructureId {
    structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![left, right],
    })
}

fn definition(
    module: &mut MonoCatModule,
    name: &str,
    root: MonoCatId,
    source: crate::pcg::ids::StructureId,
    target: crate::pcg::ids::StructureId,
    parameters: u16,
) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind: DefinitionKind::Function,
        user_parameter_count: parameters,
        root,
        signature: Some(ConcreteMorphismSignature { source, target }),
        provenance: SourceAnchor::default(),
    })
}

// SOURCE: The derive path cannot seed a Product hint into a fresh semantic
// variable. Structured hand-authored cases use the existing checked fixture
// boundary, with explicit logical source/target types for every visited node.
// This helper does not alter production inference or construct physical widths.
fn annotate_product_fixture(module: &mut MonoCatModule, structures: &mut StructureGraph) {
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::ids::{SemanticObjectId, StructureId};
    fn product_id(
        structures: &mut StructureGraph,
        left: StructureId,
        right: StructureId,
    ) -> StructureId {
        if let Some(id) = structures.nodes.iter().find_map(|(id, value)| match value {
            ConcreteStructure::Product { fields } if fields.as_slice() == [left, right] => Some(id),
            _ => None,
        }) {
            return id;
        }
        product(structures, left, right)
    }
    fn walk(
        module: &mut MonoCatModule,
        structures: &mut StructureGraph,
        id: MonoCatId,
        input: StructureId,
    ) -> StructureId {
        let value = module.graph.get_node(id).unwrap().clone();
        let output = match value {
            MonoCatNode::CatIdentity => input,
            MonoCatNode::CatConstant(value) => {
                assert!(value.parse::<i64>().is_ok());
                structures
                    .nodes
                    .iter()
                    .find_map(|(id, value)| {
                        (matches!(value, ConcreteStructure::Scalar(ScalarStructure::I64))
                            && structures.recorded_realization(id)
                                == Some(crate::structure_graph::MachineScalar::MachineI64))
                        .then_some(id)
                    })
                    .unwrap()
            }
            MonoCatNode::CatCompose { outer, inner } => {
                let intermediate = walk(module, structures, inner, input);
                walk(module, structures, outer, intermediate)
            }
            MonoCatNode::CatFanout { left, right } => {
                let left = walk(module, structures, left, input);
                let right = walk(module, structures, right, input);
                product_id(structures, left, right)
            }
            MonoCatNode::CatFst | MonoCatNode::CatSnd => {
                let ConcreteStructure::Product { fields } = &structures.nodes[input] else {
                    panic!("fixture projection requires a logical product");
                };
                assert_eq!(fields.len(), 2);
                fields[usize::from(matches!(value, MonoCatNode::CatSnd))]
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let signature = module.definitions[callee].signature.clone().unwrap();
                assert_eq!(walk(module, structures, args, input), signature.source);
                signature.target
            }
            other => panic!("unsupported node in own product fixture: {other:?}"),
        };
        let signature = ConcreteMorphismSignature {
            source: input,
            target: output,
        };
        if let Some(previous) = &module.node_signatures[id] {
            assert_eq!(previous, &signature);
        }
        module.node_signatures[id] = Some(signature);
        output
    }
    fn object(
        module: &mut MonoCatModule,
        structures: &StructureGraph,
        id: StructureId,
        known: &mut std::collections::BTreeMap<StructureId, SemanticObjectId>,
    ) -> SemanticObjectId {
        if let Some(object) = known.get(&id) {
            return *object;
        }
        let value = match &structures.nodes[id] {
            ConcreteStructure::Unit => SemanticObject::Unit,
            ConcreteStructure::Scalar(ScalarStructure::I64)
                if structures.recorded_realization(id)
                    == Some(crate::structure_graph::MachineScalar::MachineI64) =>
            {
                SemanticObject::I64
            }
            ConcreteStructure::Product { fields } => SemanticObject::Product(
                fields
                    .iter()
                    .map(|field| object(module, structures, *field, known))
                    .collect(),
            ),
            other => panic!("unsupported own fixture type: {other:?}"),
        };
        let result = module.callable_signatures.objects.push(value);
        known.insert(id, result);
        result
    }
    let definitions = module.definitions.keys().collect::<Vec<_>>();
    for definition in &definitions {
        let owner = module.definitions[*definition].clone();
        let signature = owner.signature.unwrap();
        assert_eq!(
            walk(module, structures, owner.root, signature.source),
            signature.target
        );
    }
    let mut known = std::collections::BTreeMap::new();
    let signatures = module
        .node_signatures
        .iter()
        .filter_map(|(node, signature)| signature.clone().map(|s| (node, s)))
        .collect::<Vec<_>>();
    for (node, signature) in signatures {
        let source = object(module, structures, signature.source, &mut known);
        let target = object(module, structures, signature.target, &mut known);
        module.node_semantic_signatures[node] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature { source, target });
    }
    for definition in definitions {
        let signature = module.definitions[definition].signature.clone().unwrap();
        let domain = object(module, structures, signature.source, &mut known);
        let codomain = object(module, structures, signature.target, &mut known);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(codomain);
    }
}

fn classify(mut module: MonoCatModule, mut structures: StructureGraph) -> LowerableMonoCatModule {
    let structured = module.definitions.values().any(|owner| {
        owner.signature.as_ref().is_some_and(|s| {
            matches!(
                structures.nodes[s.source],
                ConcreteStructure::Product { .. }
            ) || matches!(
                structures.nodes[s.target],
                ConcreteStructure::Product { .. }
            )
        })
    });
    if structured {
        // SOURCE: derive normally installs the erased callable carrier. The
        // existing-fixture boundary preserves the supplied structure arena.
        if !structures
            .nodes
            .values()
            .any(|s| matches!(s, ConcreteStructure::Closure))
        {
            structures.nodes.push(ConcreteStructure::Closure);
        }
        annotate_product_fixture(&mut module, &mut structures);
    }
    let program = crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    );
    let erased =
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(program).unwrap();
    let typed = if structured {
        crate::compiler::semantic_signature::validate_existing(erased).unwrap()
    } else {
        crate::compiler::semantic_signature::derive(erased).unwrap()
    };
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized = optimize_categorical_module_for_target(
        materialized,
        SelectedTarget::bootstrap_host(),
        &CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    RepresentationClassifier::classify(TargetSignedMonoCatProgram::validate(optimized).unwrap())
        .unwrap()
}

fn lower(module: MonoCatModule, structures: StructureGraph) -> LirModule {
    SSALowerer::lower(classify(module, structures)).unwrap()
}

fn entry(module: &LirModule, definition: DefId) -> LirFunctionId {
    module
        .functions
        .iter()
        .find(|(_, f)| f.source_def_id() == Some(definition))
        .unwrap()
        .0
}

fn control_text(module: &LirModule) -> String {
    let mut text = crate::lir::printer::LirPrinter::print(module);
    for (id, function) in module.functions.iter() {
        text.push_str(&format!(
            "function {id:?} entry={:?}\n",
            function.entry_block
        ));
        for (id, value) in function.values.iter() {
            text.push_str(&format!("value {id:?} rep={:?} type={:?} ownership={:?} atom={:?} environment={:?} definition={:?} provenance={:?}\n",
                value.representation, value.lir_type, value.ownership, value.ownership_atom,
                value.environment_origin, value.definition, value.provenance));
        }
        let provenance = &function.ownership_provenance;
        text.push_str(&format!("bundles={:?}\natoms={:?}\ntokens={:?}\nregions={:?}\nphis={:?}\naggregate_consumes={:?}\nsum_consumes={:?}\nedge_plans={:?}\n",
            provenance.bundles, provenance.atoms, provenance.tokens, provenance.regions,
            provenance.phis, provenance.aggregate_consumes, provenance.sum_consumes, provenance.edge_plans));
    }
    text
}

fn both(module: LirModule, definition: DefId, arguments: &[i64], expected: &[i64], label: &str) {
    let function = entry(&module, definition);
    let arguments_i = arguments
        .iter()
        .copied()
        .map(RuntimeValue::I64)
        .collect::<Vec<_>>();
    let interpreted = Interpreter::validate(&module)
        .unwrap()
        .call(function, &arguments_i)
        .unwrap();
    let interpreted = interpreted
        .into_iter()
        .map(|v| match v {
            RuntimeValue::I64(v) => v,
            other => panic!("unexpected interpreter value: {other:?}"),
        })
        .collect::<Vec<_>>();
    let target = module.selected_target.clone();
    let validated = crate::lir::validated::OwnershipValidatedLirModule::validate(module).unwrap();
    let legal = crate::compiler::storage_legalizer::legalize_storage(validated, &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let arguments_n = arguments
        .iter()
        .copied()
        .map(NativeScalar::I64)
        .collect::<Vec<_>>();
    let native = artifact.invoke(function, &arguments_n).unwrap();
    println!(
        "S0001_F01 {label} interpreter={interpreted:?} native={native:?} expected={expected:?}"
    );
    assert_eq!(
        interpreted, expected,
        "independent interpreter value oracle: {label}"
    );
    assert_eq!(
        native,
        ExecutionOutcome::Returned(expected.iter().copied().map(NativeScalar::I64).collect()),
        "independent native value oracle: {label}"
    );
}

fn balanced(graph: &mut MonoCatGraph) -> MonoCatId {
    let [a, b, c, d] = constants(graph);
    let left = pair(graph, a, b);
    let right = pair(graph, c, d);
    pair(graph, left, right)
}

fn snd_fst(graph: &mut MonoCatGraph) -> MonoCatId {
    let fst = node(graph, MonoCatNode::CatFst);
    let snd = node(graph, MonoCatNode::CatSnd);
    compose(graph, snd, fst)
}

#[test]
fn s0001_f01_r1_balanced_literal_returns_two_on_both_engines() {
    let mut graph = MonoCatGraph::new();
    let tuple = balanced(&mut graph);
    let select = snd_fst(&mut graph);
    let root = compose(&mut graph, select, tuple);
    let (structures, unit, i64) = structures();
    let mut module = MonoCatModule::new(graph);
    let main = definition(&mut module, "main", root, unit, i64, 0);
    both(lower(module, structures), main, &[], &[2], "R1");
}

fn right_nested(second: bool) {
    let mut graph = MonoCatGraph::new();
    let [a, b, c, _] = constants(&mut graph);
    let right = pair(&mut graph, b, c);
    let tuple = pair(&mut graph, a, right);
    let select = node(
        &mut graph,
        if second {
            MonoCatNode::CatSnd
        } else {
            MonoCatNode::CatFst
        },
    );
    let root = compose(&mut graph, select, tuple);
    let (mut structures, unit, i64) = structures();
    let pair_type = product(&mut structures, i64, i64);
    let mut module = MonoCatModule::new(graph);
    let main = definition(
        &mut module,
        "main",
        root,
        unit,
        if second { pair_type } else { i64 },
        0,
    );
    let lir = lower(module, structures);
    let function = &lir.functions[entry(&lir, main)];
    let returned = function
        .blocks
        .values()
        .find_map(|b| match b.terminator.as_ref().map(|t| &t.operation) {
            Some(crate::lir::inst::Terminator::Return { values }) => Some(values.len()),
            _ => None,
        })
        .unwrap();
    println!("S0001_F01 R2 second={second} lowered_return_width={returned}");
    assert_eq!(
        returned,
        if second { 2 } else { 1 },
        "R2 flat return width before engine validation"
    );
    both(
        lir,
        main,
        &[],
        if second { &[2, 3] } else { &[1] },
        if second { "R2_SND" } else { "R2_FST" },
    );
}

#[test]
fn s0001_f01_r2_right_nested_fst_is_the_whole_left_field() {
    right_nested(false);
}

#[test]
fn s0001_f01_r2_right_nested_snd_is_the_whole_right_field() {
    right_nested(true);
}

#[test]
fn s0001_f01_r3_product_parameter_cannot_be_literal_folded() {
    let mut graph = MonoCatGraph::new();
    let root = snd_fst(&mut graph);
    let (mut structures, _, i64) = structures();
    let pair_type = product(&mut structures, i64, i64);
    let input = product(&mut structures, pair_type, pair_type);
    let mut module = MonoCatModule::new(graph);
    let main = definition(&mut module, "parameter", root, input, i64, 1);
    both(lower(module, structures), main, &[1, 2, 3, 4], &[2], "R3");
}

#[test]
fn s0001_f01_multi_result_call_keeps_its_product_representation() {
    let mut graph = MonoCatGraph::new();
    let [a, b, _, _] = constants(&mut graph);
    let tuple = pair(&mut graph, a, b);
    let unit_arg = node(&mut graph, MonoCatNode::CatIdentity);
    let (mut structures, unit, i64) = structures();
    let pair_type = product(&mut structures, i64, i64);
    let mut module = MonoCatModule::new(graph);
    let make = definition(&mut module, "make", tuple, unit, pair_type, 0);
    let call = node(
        &mut module.graph,
        MonoCatNode::CatApplyStatic {
            callee: make,
            args: unit_arg,
        },
    );
    let select = node(&mut module.graph, MonoCatNode::CatSnd);
    let root = compose(&mut module.graph, select, call);
    let main = definition(&mut module, "main", root, unit, i64, 0);
    let lir = lower(module, structures);
    let function = &lir.functions[entry(&lir, main)];
    let results = &function
        .instructions
        .values()
        .find(|i| matches!(i.operation, Instruction::CallStatic { .. }))
        .unwrap()
        .results;
    let bundles = function
        .ownership_provenance
        .bundles
        .values()
        .filter(|b| b.values.as_slice() == results.as_slice())
        .collect::<Vec<_>>();
    println!("S0001_F01 CALL_BUNDLE results={results:?} records={bundles:?}");
    assert!(
        bundles
            .iter()
            .any(|b| lir.representations.entries[b.representation]
                .aggregate
                .is_some()
                && lir.representations.entries[b.representation]
                    .components
                    .len()
                    == 2),
        "multi-result call requires its whole product representation"
    );
    both(lir, main, &[], &[2], "MULTI_CALL");
}

#[test]
fn s0001_f01_unit_fields_retain_their_zero_width() {
    for right_unit in [false, true] {
        let mut graph = MonoCatGraph::new();
        let unit_node = node(&mut graph, MonoCatNode::CatIdentity);
        let value = node(&mut graph, MonoCatNode::CatConstant("7".into()));
        let tuple = if right_unit {
            pair(&mut graph, value, unit_node)
        } else {
            pair(&mut graph, unit_node, value)
        };
        let select = node(
            &mut graph,
            if right_unit {
                MonoCatNode::CatSnd
            } else {
                MonoCatNode::CatFst
            },
        );
        let root = compose(&mut graph, select, tuple);
        let (structures, unit, _) = structures();
        let mut module = MonoCatModule::new(graph);
        let main = definition(&mut module, "unit_field", root, unit, unit, 0);
        both(lower(module, structures), main, &[], &[], "UNIT");
    }
}

#[test]
fn s0001_f01_missing_widths_refuse_before_lir_creation() {
    let mut graph = MonoCatGraph::new();
    let tuple = balanced(&mut graph);
    let fst = node(&mut graph, MonoCatNode::CatFst);
    let snd = node(&mut graph, MonoCatNode::CatSnd);
    let select = compose(&mut graph, snd, fst);
    let root = compose(&mut graph, select, tuple);
    let (structures, unit, i64) = structures();
    let mut module = MonoCatModule::new(graph);
    definition(&mut module, "main", root, unit, i64, 0);
    let mut source = classify(module, structures).open_for_ssa_lowering(SsaLoweringAccess::new());
    source.module.node_semantic_signatures[fst] = None;
    source.module.node_signatures[fst] = None;
    let error = match SSALowerer::lower_once(&source) {
        Ok(_) => panic!("missing field widths were accepted"),
        Err(e) => e,
    };
    println!("S0001_F01 MISSING_WIDTH {error:?}");
    assert!(error.to_string().contains("lacks classified field widths"));
}

#[test]
fn s0001_f01_left_associated_binder_control_keeps_the_selected_value() {
    for parameters in 1..=5 {
        let mut graph = MonoCatGraph::new();
        let fst = node(&mut graph, MonoCatNode::CatFst);
        let snd = node(&mut graph, MonoCatNode::CatSnd);
        let root = if parameters == 1 {
            snd
        } else {
            compose(&mut graph, snd, fst)
        };
        let (mut structures, unit, i64) = structures();
        let mut input = unit;
        for _ in 0..parameters {
            input = product(&mut structures, input, i64);
        }
        let mut module = MonoCatModule::new(graph);
        let main = definition(&mut module, "binder", root, input, i64, parameters as u16);
        let lir = lower(module, structures);
        println!(
            "S0001_F01 BINDER_LIR_BEGIN parameters={parameters}\n{}S0001_F01 BINDER_LIR_END",
            control_text(&lir)
        );
        let args = (1..=parameters).map(i64::from).collect::<Vec<_>>();
        both(
            lir,
            main,
            &args,
            &[i64::from(if parameters == 1 { 1 } else { parameters - 1 })],
            "BINDER",
        );
    }
}

#[test]
fn s0001_f01_scalar_call_control_is_unchanged() {
    let mut graph = MonoCatGraph::new();
    let identity = node(&mut graph, MonoCatNode::CatIdentity);
    let value = node(&mut graph, MonoCatNode::CatConstant("17".into()));
    let (structures, unit, i64) = structures();
    let mut module = MonoCatModule::new(graph);
    let id = definition(&mut module, "id", identity, i64, i64, 1);
    let root = node(
        &mut module.graph,
        MonoCatNode::CatApplyStatic {
            callee: id,
            args: value,
        },
    );
    let main = definition(&mut module, "main", root, unit, i64, 0);
    let lir = lower(module, structures);
    println!(
        "S0001_F01 SCALAR_CALL_LIR_BEGIN\n{}S0001_F01 SCALAR_CALL_LIR_END",
        control_text(&lir)
    );
    both(lir, main, &[], &[17], "SCALAR_CALL");
}

#[test]
fn s0001_f01_shared_closure_binder_without_node_signatures_is_preserved() {
    use crate::pcg::arena::CaptureSourceAuthority;
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::ids::BoundId;
    let (mut structures, _, i64) = structures();
    let closure_type = structures.nodes.push(ConcreteStructure::Closure);
    let source_type = product(&mut structures, closure_type, i64);
    let mut graph = MonoCatGraph::new();
    let fst = node(&mut graph, MonoCatNode::CatFst);
    let captured = compose(&mut graph, fst, fst);
    let argument = node(&mut graph, MonoCatNode::CatSnd);
    let arguments = pair(&mut graph, captured, argument);
    let add = node(
        &mut graph,
        MonoCatNode::CatPrimitive {
            primitive: crate::pcg::primitive::PrimitiveId::I64AddWrapping,
            arity: 2,
        },
    );
    let body = compose(&mut graph, add, arguments);
    let mut module = MonoCatModule::new(graph);
    let helper = definition(&mut module, "binder_helper", body, source_type, i64, 1);
    module.definitions[helper].kind = DefinitionKind::Closure;
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[helper] = Some(protocol);
    module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
    let curry = node(
        &mut module.graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
    );
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    module.node_semantic_signatures[curry] =
        Some(crate::pcg::callable_signature::SemanticMorphismSignature {
            source: i64_object,
            target: callable,
        });
    module.capture_source_authorities.insert(
        (curry, BoundId::from_u32(0)),
        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
    );
    let three = node(&mut module.graph, MonoCatNode::CatConstant("3".into()));
    let root = node(
        &mut module.graph,
        MonoCatNode::CatEval {
            closure: curry,
            arguments: smallvec::smallvec![three],
        },
    );
    let main = definition(&mut module, "main", root, i64, i64, 1);
    for owner in module.definitions.values() {
        module.node_signatures[owner.root] = owner.signature.clone();
    }
    assert!(module.node_signatures[fst].is_none());
    let erased = crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(
        crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
            module, structures,
        ),
    )
    .unwrap();
    let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized = optimize_categorical_module_for_target(
        materialized,
        SelectedTarget::bootstrap_host(),
        &CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    let classified = RepresentationClassifier::classify(
        TargetSignedMonoCatProgram::validate(optimized).unwrap(),
    )
    .unwrap();
    let lir = SSALowerer::lower(classified).unwrap();
    println!(
        "S0001_F01 SHARED_BINDER_LIR_BEGIN\n{}S0001_F01 SHARED_BINDER_LIR_END",
        control_text(&lir)
    );
    both(lir, main, &[5], &[8], "SHARED_BINDER");
}

#[test]
fn s0001_f01_g0079_01_annotated_callable_pair_reaches_storage_proof() {
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    let mut structures = StructureGraph::new();
    let closure = structures.nodes.push(ConcreteStructure::Closure);
    let pair = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure, closure],
    });
    let mut graph = MonoCatGraph::new();
    let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let snd = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let root = graph.add_node(
        MonoCatNode::CatFanout {
            left: fst,
            right: snd,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let definition = module.definitions.push(MonoCatDefinition {
        name: "consume_callable_pair".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 2,
        root,
        signature: Some(crate::lir::types::ConcreteMorphismSignature {
            source: pair,
            target: pair,
        }),
        provenance: SourceAnchor::default(),
    });
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let callable_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    let callable_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(callable_signature));
    let pair_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            callable_object,
            callable_object,
        ]));
    let function_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair_object,
        codomain: pair_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(function_signature);
    module.callable_signatures.outputs_by_definition[definition] = Some(pair_object);

    // SOURCE: exact logical projection authorities for this defensive fixture.
    for projection in [fst, snd] {
        module.node_signatures[projection] = Some(crate::lir::types::ConcreteMorphismSignature {
            source: pair,
            target: closure,
        });
        module.node_semantic_signatures[projection] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                source: pair_object,
                target: callable_object,
            });
    }

    module.node_signatures[root] = module.definitions[definition].signature.clone();
    let erased = crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(
        crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
            module, structures,
        ),
    )
    .unwrap();
    let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
    let optimized = optimize_categorical_module_for_target(
        materialized,
        SelectedTarget::bootstrap_host(),
        &CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    let classified = RepresentationClassifier::classify(
        TargetSignedMonoCatProgram::validate(optimized).unwrap(),
    )
    .unwrap();
    match SSALowerer::lower(classified) {
        Err(error) => {
            println!("S0001_F01 G0079_01 STORAGE_PROOF {error}");
            assert!(
                error
                    .to_string()
                    .contains("requires an explicit exclusive storage proof"),
                "{error}"
            );
        }
        Ok(lir) => {
            let function = &lir.functions[entry(&lir, definition)];
            assert_eq!(function.ownership_provenance.aggregate_consumes.len(), 1);
            assert_eq!(
                function
                    .instructions
                    .values()
                    .filter(|i| matches!(i.operation, Instruction::ConsumeAggregate { .. }))
                    .count(),
                1
            );
            assert!(!function.instructions.values().any(|i| matches!(
                i.operation,
                Instruction::Retain { .. } | Instruction::Release { .. }
            )));
            crate::lir::ownership_validator::OwnershipValidator::validate(&lir).unwrap();
            println!("S0001_F01 G0079_01 CONSUME_AGGREGATE verified");
        }
    }
}
