//! Diagnostic positive-oracle probes of actual production functions.
//! Explicit concrete inputs model completed inference; this is not a source-
//! reachability proof or a replacement for derive() integration after the repair.
use super::*;
use crate::compiler::callable_materialization::review_probe_initializer_entry_predecessors;
use crate::compiler::callable_materialization::review_probe_logical_parameters;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;

fn product(a: SemanticType, b: SemanticType) -> SemanticType {
    SemanticType::Product(vec![a, b].into())
}

fn nested() -> SemanticType {
    product(
        SemanticType::I64,
        product(SemanticType::Bool, SemanticType::I64),
    )
}

fn bare(kind: DefinitionKind, count: u16) -> (MonoCatModule, DefId) {
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(
        MonoCatNode::CatConstant("7".into()),
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let definition = module.definitions.push(MonoCatDefinition {
        name: "entry_probe".into(),
        kind,
        user_parameter_count: count,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    (module, definition)
}

fn published(kind: DefinitionKind, parameters: Vec<SemanticType>) -> (MonoCatModule, DefId) {
    let (mut module, definition) = bare(kind, parameters.len().try_into().unwrap());
    let input = if kind == DefinitionKind::Closure {
        parameter_tuple(
            std::iter::once(SemanticType::Environment(SemanticBox::new(
                SemanticType::Unit,
            )))
            .chain(parameters)
            .collect(),
        )
    } else {
        parameter_tuple(parameters)
    };
    // Exercise the actual producer. Never insert the expected signature/table.
    let root = module.definitions[definition].root;
    let node_types = [(
        root,
        DefinitionTypes {
            input: input.clone(),
            output: SemanticType::I64,
        },
    )];
    let (table, nodes, bodies, iterate_authorities) = build_callable_signatures(
        &module,
        &[(definition, input, SemanticType::I64)],
        &node_types,
    )
    .unwrap();
    module.callable_signatures = table;
    module.node_semantic_signatures = nodes;
    module.projection_bodies = bodies;
    module.iterate_semantic_authorities = iterate_authorities;
    (module, definition)
}

fn decoded(
    table: &CallableSignatureTable,
    object: crate::pcg::ids::SemanticObjectId,
) -> SemanticType {
    match &table.objects[object] {
        SemanticObject::Unit => SemanticType::Unit,
        SemanticObject::I64 => SemanticType::I64,
        SemanticObject::Bool => SemanticType::Bool,
        SemanticObject::Product(fields) => {
            SemanticType::Product(fields.iter().map(|o| decoded(table, *o)).collect())
        }
        SemanticObject::Sum(fields) => {
            SemanticType::Sum(fields.iter().map(|o| decoded(table, *o)).collect())
        }
        SemanticObject::Callable(id) => {
            let signature = table.semantic(*id).unwrap();
            SemanticType::Callable {
                domain: SemanticBox::new(decoded(table, signature.domain)),
                codomain: SemanticBox::new(decoded(table, signature.codomain)),
            }
        }
    }
}

#[test]
fn projection_body_packing_preserves_whole_arguments_and_scalar_scaffold() {
    for parameters in [
        vec![],
        vec![nested()],
        vec![SemanticType::I64, SemanticType::Bool],
    ] {
        let expected = parameter_tuple(
            std::iter::once(SemanticType::Unit)
                .chain(parameters.clone())
                .collect(),
        );
        let (module, owner) = published(DefinitionKind::Closure, parameters.clone());
        let body = module
            .projection_bodies
            .body(&module, owner)
            .unwrap()
            .unwrap();
        assert_eq!(decoded(&module.callable_signatures, body.input()), expected);
        let invocation = module
            .callable_signatures
            .semantic(module.callable_signatures.by_definition[owner].unwrap())
            .unwrap();
        assert_eq!(
            decoded(&module.callable_signatures, invocation.domain),
            parameter_tuple(parameters)
        );
        assert_eq!(
            decoded(
                &module.callable_signatures,
                body.result(body.root()).unwrap()
            ),
            SemanticType::I64
        );
        assert!(
            module
                .node_semantic_signatures
                .get(body.root())
                .and_then(Option::as_ref)
                .is_none()
        );
    }
}

#[test]
fn projection_body_nested_payload_keeps_the_lexical_projection_path() {
    let x = SemanticType::Callable {
        domain: SemanticBox::new(SemanticType::I64),
        codomain: SemanticBox::new(SemanticType::Bool),
    };
    let (mut module, owner) = bare(DefinitionKind::Closure, 1);
    let input = product(
        SemanticType::Environment(SemanticBox::new(product(
            SemanticType::Environment(SemanticBox::new(SemanticType::Unit)),
            x.clone(),
        ))),
        SemanticType::I64,
    );
    let fst = module
        .graph
        .add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
    let snd = module
        .graph
        .add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            inner: fst,
            outer: snd,
        },
        SourceAnchor::Synthetic,
    );
    module.definitions[owner].root = root;
    // Supply the lexical input constraint, then let the actual inference rules
    // establish both projections and their callable result before publication.
    let structures = StructureGraph::new();
    let mut derivation = Derivation::new(&module, &structures).unwrap();
    let inferred_input = derivation.definition_types(owner).unwrap().input;
    derivation.solver.unify(inferred_input, input).unwrap();
    let (definitions, nodes) = derivation.derive_all().unwrap();
    let (table, signatures, bodies, iterate_authorities) =
        build_callable_signatures(&module, &definitions, &nodes).unwrap();
    module.callable_signatures = table;
    module.node_semantic_signatures = signatures;
    module.projection_bodies = bodies;
    module.iterate_semantic_authorities = iterate_authorities;
    let body = module
        .projection_bodies
        .body(&module, owner)
        .unwrap()
        .unwrap();
    assert_eq!(
        decoded(&module.callable_signatures, body.input()),
        product(product(SemanticType::Unit, x.clone()), SemanticType::I64)
    );
    let SemanticObject::Product(fields) = &module.callable_signatures.objects[body.input()] else {
        panic!("outer product")
    };
    let SemanticObject::Product(captures) = &module.callable_signatures.objects[fields[0]] else {
        panic!("lexical product")
    };
    let SemanticObject::Callable(captured_protocol) =
        module.callable_signatures.objects[captures[1]]
    else {
        panic!("whole callable x")
    };
    let SemanticObject::Callable(result_protocol) =
        module.callable_signatures.objects[body.result(root).unwrap()]
    else {
        panic!("independent callable result")
    };
    let SemanticObject::Callable(published_protocol) = module.callable_signatures.objects
        [module.callable_signatures.outputs_by_definition[owner].unwrap()]
    else {
        panic!("published callable")
    };
    assert_eq!(captured_protocol, published_protocol);
    assert_eq!(result_protocol, published_protocol);
    // A same-shaped protocol allocated elsewhere is not selected by shape lookup.
    assert_eq!(decoded(&module.callable_signatures, captures[1]), x);
    let mut foreign = module.clone();
    let other = foreign.definitions.push(foreign.definitions[owner].clone());
    foreign
        .projection_bodies
        .0
        .insert(other, foreign.projection_bodies.0[&owner].clone());
    // Same root and arity do not permit substitution for another definition.
    assert!(foreign.projection_bodies.body(&foreign, other).is_err());
    let mut wrong = module.clone();
    wrong.definitions[owner].user_parameter_count = 2;
    assert!(wrong.projection_bodies.body(&wrong, owner).is_err());
    wrong.definitions[owner].user_parameter_count = 1;
    wrong.definitions[owner].root = MonoCatId::from_u32(9999);
    assert!(wrong.projection_bodies.body(&wrong, owner).is_err());
}

#[test]
fn projection_body_does_not_certify_indexed_capture_from_a_solved_result() {
    let (mut module, owner) = bare(DefinitionKind::Closure, 0);
    let env = module.definitions[owner].root;
    let root = module.graph.add_node(
        MonoCatNode::CatCaptureAccess {
            env,
            capture_index: 99,
        },
        SourceAnchor::Synthetic,
    );
    module.definitions[owner].root = root;
    let input = SemanticType::Environment(SemanticBox::new(product(
        SemanticType::I64,
        SemanticType::Bool,
    )));
    let nodes = [
        (
            root,
            DefinitionTypes {
                input: input.clone(),
                output: SemanticType::I64,
            },
        ),
        (
            env,
            DefinitionTypes {
                input: input.clone(),
                output: SemanticType::I64,
            },
        ),
    ];
    let (_, _, bodies, _) =
        build_callable_signatures(&module, &[(owner, input, SemanticType::I64)], &nodes).unwrap();
    assert!(bodies.body(&module, owner).unwrap().is_none());
}

fn domain(module: &MonoCatModule, definition: DefId) -> SemanticType {
    let table = &module.callable_signatures;
    decoded(
        table,
        table
            .semantic(table.by_definition[definition].unwrap())
            .unwrap()
            .domain,
    )
}

#[test]
fn ei77_source_results_distinguish_solved_output_from_projection() {
    let (mut module, owner) = bare(DefinitionKind::Closure, 0);
    let leaf = module.definitions[owner].root;
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: leaf,
            inner: leaf,
        },
        SourceAnchor::Synthetic,
    );
    module.definitions[owner].root = root;
    let input = SemanticType::Environment(SemanticBox::new(SemanticType::Unit));
    for output in [
        SemanticType::I64,
        SemanticType::Environment(SemanticBox::new(SemanticType::I64)),
    ] {
        let nodes = [
            (
                leaf,
                DefinitionTypes {
                    input: input.clone(),
                    output: output.clone(),
                },
            ),
            (
                root,
                DefinitionTypes {
                    input: input.clone(),
                    output: SemanticType::I64,
                },
            ),
        ];
        // A concrete producer probe, not an alternative textual-source proof.
        let (table, signatures, bodies, _) = build_callable_signatures(
            &module,
            &[(owner, input.clone(), SemanticType::I64)],
            &nodes,
        )
        .unwrap();
        assert!(signatures.get(leaf).and_then(Option::as_ref).is_none());
        let body = bodies.body(&module, owner).unwrap().unwrap();
        assert_eq!(
            decoded(&table, body.result(leaf).unwrap()),
            SemanticType::I64
        );
        assert_eq!(
            body.source_result(leaf).is_some(),
            matches!(output, SemanticType::I64)
        );
        assert_eq!(body.source_result(root), body.result(root));
        let mut flag_only = bodies.clone();
        flag_only
            .0
            .get_mut(&owner)
            .unwrap()
            .results
            .get_mut(&leaf)
            .unwrap()
            .source_output ^= true;
        assert_ne!(flag_only, bodies);
        assert_eq!(
            flag_only.roots().collect::<Vec<_>>(),
            bodies.roots().collect::<Vec<_>>()
        );
        assert_eq!(
            flag_only.records().collect::<Vec<_>>(),
            bodies.records().collect::<Vec<_>>()
        );
        assert_eq!(body.source_result(MonoCatId::from_u32(9999)), None);
        let mut foreign = module.clone();
        let other = foreign.definitions.push(foreign.definitions[owner].clone());
        let mut changed = bodies.clone();
        changed.0.insert(other, changed.0[&owner].clone());
        assert!(changed.body(&foreign, other).is_err());
        foreign.definitions[owner].root = leaf;
        assert!(bodies.body(&foreign, owner).is_err());
        foreign.definitions[owner].root = root;
        foreign.definitions[owner].user_parameter_count = 1;
        assert!(bodies.body(&foreign, owner).is_err());
    }
}

#[test]
fn entry_review_function_control_keeps_one_whole_product() {
    let (module, definition) = published(DefinitionKind::Function, vec![nested()]);
    assert_eq!(domain(&module, definition), nested());
    let got = review_probe_logical_parameters(&module, definition).unwrap();
    assert_eq!(
        got.into_iter()
            .map(|o| decoded(&module.callable_signatures, o))
            .collect::<Vec<_>>(),
        vec![nested()]
    );
}

#[test]
fn entry_review_closure_producer_keeps_one_nested_product() {
    let (module, definition) = published(DefinitionKind::Closure, vec![nested()]);
    assert_eq!(
        domain(&module, definition),
        nested(),
        "remove environment, not argument grouping"
    );
}

#[test]
fn entry_review_closure_producer_keeps_two_parameter_boundaries() {
    let (module, definition) = published(
        DefinitionKind::Closure,
        vec![
            SemanticType::I64,
            product(SemanticType::Bool, SemanticType::I64),
        ],
    );
    assert_eq!(
        domain(&module, definition),
        nested(),
        "second argument remains the complete Bool/I64 product"
    );
}

#[test]
fn entry_review_zero_arguments_and_one_unit_remain_distinct() {
    for kind in [DefinitionKind::Function, DefinitionKind::Closure] {
        let (zero, zero_def) = published(kind, vec![]);
        let (unit, unit_def) = published(kind, vec![SemanticType::Unit]);
        assert_eq!(domain(&zero, zero_def), SemanticType::Unit);
        assert_eq!(domain(&unit, unit_def), SemanticType::Unit);
        assert!(
            review_probe_logical_parameters(&zero, zero_def)
                .unwrap()
                .is_empty()
        );
        let logical = review_probe_logical_parameters(&unit, unit_def).unwrap();
        assert_eq!(logical.len(), 1);
        assert_eq!(
            decoded(&unit.callable_signatures, logical[0]),
            SemanticType::Unit
        );
    }
}

#[test]
fn entry_review_multiple_whole_parameters_survive_both_boundaries() {
    let parameters = vec![
        nested(),
        SemanticType::Unit,
        product(SemanticType::Bool, nested()),
    ];
    for kind in [DefinitionKind::Function, DefinitionKind::Closure] {
        let (module, definition) = published(kind, parameters.clone());
        assert_eq!(
            domain(&module, definition),
            parameter_tuple(parameters.clone())
        );
        let logical = review_probe_logical_parameters(&module, definition).unwrap();
        assert_eq!(
            logical
                .into_iter()
                .map(|o| decoded(&module.callable_signatures, o))
                .collect::<Vec<_>>(),
            parameters
        );
    }
}

#[test]
fn entry_review_closure_spine_rejects_missing_or_wrong_environment() {
    let env = SemanticType::Environment(SemanticBox::new(nested()));
    let (captures, parameters) =
        closure_body_parameters(parameter_tuple(vec![env.clone(), nested()]), 1).unwrap();
    assert_eq!(*captures, nested());
    assert_eq!(parameters, vec![nested()]);
    assert!(closure_body_parameters(env.clone(), 1).is_err());
    assert!(closure_body_parameters(SemanticType::Unit, 0).is_err());
    assert!(closure_body_parameters(product(SemanticType::I64, nested()), 1).is_err());
    assert!(
        closure_body_parameters(
            SemanticType::Product(vec![env, SemanticType::I64, SemanticType::Bool].into()),
            1
        )
        .is_err()
    );
}

#[test]
fn entry_review_i1_reads_environment_free_scalar_once() {
    let (module, definition) = published(DefinitionKind::Closure, vec![SemanticType::I64]);
    assert_eq!(
        domain(&module, definition),
        SemanticType::I64,
        "producer setup"
    );
    let got = review_probe_logical_parameters(&module, definition).map(|objects| {
        objects
            .into_iter()
            .map(|o| decoded(&module.callable_signatures, o))
            .collect::<Vec<_>>()
    });
    assert_eq!(got, Ok(vec![SemanticType::I64]));
}

#[test]
fn entry_review_i1_keeps_product_argument_instead_of_last_field() {
    let parameter = product(SemanticType::I64, SemanticType::Bool);
    let (module, definition) = published(DefinitionKind::Closure, vec![parameter.clone()]);
    assert_eq!(
        domain(&module, definition),
        parameter,
        "flat pair producer setup"
    );
    let got = review_probe_logical_parameters(&module, definition).map(|objects| {
        objects
            .into_iter()
            .map(|o| decoded(&module.callable_signatures, o))
            .collect::<Vec<_>>()
    });
    assert_eq!(got, Ok(vec![parameter]));
}

#[test]
fn entry_review_environment_removal_commutes_with_substitution() {
    let (module, definition) = bare(DefinitionKind::Closure, 1);
    let mut derivation = Derivation::new(&module, &StructureGraph::new()).unwrap();
    let unresolved = derivation.definition_types(definition).unwrap();
    let SemanticType::Product(parts) = unresolved.input.clone() else {
        panic!("body slots")
    };
    let parameter = parts[1].clone();
    let before = derivation.callable_type(definition).unwrap();
    derivation.solver.unify(parameter, nested()).unwrap();
    derivation
        .solver
        .unify(unresolved.output.clone(), SemanticType::I64)
        .unwrap();
    let env = match &parts[0] {
        SemanticType::Environment(captures) => SemanticType::clone(captures),
        _ => panic!("environment"),
    };
    derivation.solver.unify(env, SemanticType::Unit).unwrap();
    let resolved_before = derivation.solver.resolve(before);
    let resolved_input = derivation.solver.resolve(unresolved.input);
    let root = module.definitions[definition].root;
    let solved_node = [(
        root,
        DefinitionTypes {
            input: resolved_input.clone(),
            output: SemanticType::I64,
        },
    )];
    let (table, _, _, _) = build_callable_signatures(
        &module,
        &[(definition, resolved_input, SemanticType::I64)],
        &solved_node,
    )
    .unwrap();
    let entry = table
        .semantic(table.by_definition[definition].unwrap())
        .unwrap();
    let after = SemanticType::Callable {
        domain: SemanticBox::new(decoded(&table, entry.domain)),
        codomain: SemanticBox::new(decoded(&table, entry.codomain)),
    };
    assert_eq!(
        resolved_before,
        SemanticType::Callable {
            domain: SemanticBox::new(nested()),
            codomain: SemanticBox::new(SemanticType::I64)
        }
    );
    assert_eq!(after, resolved_before);
}

#[test]
fn entry_review_real_derivation_preserves_nested_product_closure_domain() {
    use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
    use crate::pcg::primitive::PrimitiveId;
    let mut graph = MonoCatGraph::new();
    let body = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
    let one = graph.add_node(
        MonoCatNode::CatConstant("1".into()),
        SourceAnchor::Synthetic,
    );
    let two = graph.add_node(
        MonoCatNode::CatConstant("2".into()),
        SourceAnchor::Synthetic,
    );
    let seven = graph.add_node(
        MonoCatNode::CatConstant("7".into()),
        SourceAnchor::Synthetic,
    );
    let nine = graph.add_node(
        MonoCatNode::CatConstant("9".into()),
        SourceAnchor::Synthetic,
    );
    let pair = graph.add_node(
        MonoCatNode::CatFanout {
            left: one,
            right: two,
        },
        SourceAnchor::Synthetic,
    );
    let eq = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64Eq,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let boolean = graph.add_node(
        MonoCatNode::CatCompose {
            inner: pair,
            outer: eq,
        },
        SourceAnchor::Synthetic,
    );
    let right = graph.add_node(
        MonoCatNode::CatFanout {
            left: boolean,
            right: nine,
        },
        SourceAnchor::Synthetic,
    );
    let argument = graph.add_node(
        MonoCatNode::CatFanout { left: seven, right },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "real_helper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: body,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let curry = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        SourceAnchor::Synthetic,
    );
    let root = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: curry,
            arguments: vec![argument].into(),
        },
        SourceAnchor::Synthetic,
    );
    module.definitions.push(MonoCatDefinition {
        name: "real_driver".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 0,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    assert!(module.callable_signatures.entries.is_empty());
    let erased = EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
        module,
        StructureGraph::new(),
    ))
    .unwrap();
    let typed = derive(erased).expect("real inference/publication, no supplied signatures");
    let table = &typed.module().callable_signatures;
    let protocol = table
        .semantic(table.by_definition[helper].unwrap())
        .unwrap();
    let actual_domain = decoded(table, protocol.domain);
    let actual_codomain = decoded(table, protocol.codomain);
    let logical = review_probe_logical_parameters(typed.module(), helper).map(|objects| {
        objects
            .into_iter()
            .map(|o| decoded(table, o))
            .collect::<Vec<_>>()
    });
    println!(
        "REAL_DERIVATION domain={actual_domain:?} codomain={actual_codomain:?} logical={logical:?}"
    );
    assert_eq!(
        actual_codomain,
        nested(),
        "semantic body returns exact argument"
    );
    assert_eq!(
        actual_domain,
        nested(),
        "published domain retains that same argument"
    );
    assert_eq!(logical, Ok(vec![nested()]));
}

fn initializer_entry_derive(module: MonoCatModule) -> SemanticallyTypedMonoCatProgram {
    use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
    derive(
        EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
            module,
            StructureGraph::new(),
        ))
        .unwrap(),
    )
    .expect("actual semantic inference and publication")
}

fn initializer_entry_scalar(arity: u16) -> (SemanticallyTypedMonoCatProgram, DefId) {
    let (module, definition) = bare(DefinitionKind::GlobalInitializer, arity);
    (initializer_entry_derive(module), definition)
}

fn initializer_entry_validate_fixture(
    module: MonoCatModule,
    structures: StructureGraph,
) -> Result<SemanticallyTypedMonoCatProgram, ExistingSemanticSignatureError> {
    use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
    validate_existing(
        EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
            module, structures,
        ))
        .unwrap(),
    )
}

fn initializer_entry_scalar_fixture() -> (MonoCatModule, StructureGraph, DefId) {
    let (source, definition) = initializer_entry_scalar(3);
    let mut module = source.module().clone();
    let root = module.definitions[definition].root;
    // The existing fixture boundary requires exact concrete signature IDs.
    // Production materializes equal physical shapes independently; preserve
    // all semantic facts and use the already derived root's concrete alias.
    module.definitions[definition].signature = module.node_signatures[root].clone();
    (module, source.structures().clone(), definition)
}

#[test]
fn initializer_entry_real_producer_preserves_source_arity_without_callable_entry() {
    for arity in [0, 1, 3] {
        let (source, definition) = initializer_entry_scalar(arity);
        let entry = source.initializer_entry(definition).unwrap();
        assert!(std::ptr::eq(entry.source(), &source));
        assert_eq!(entry.definition(), definition);
        assert_eq!(entry.root(), source.module().definitions[definition].root);
        assert_eq!(entry.source_arity(), arity);
        assert_eq!(entry.logical_argument_count(), 0);
        assert_eq!(
            decoded(&source.module().callable_signatures, entry.input()),
            SemanticType::Unit
        );
        assert_eq!(
            decoded(&source.module().callable_signatures, entry.output()),
            SemanticType::I64
        );
        assert!(source.module().callable_signatures.by_definition[definition].is_none());
        assert!(source.module().callable_signatures.entries.is_empty());
    }
}

#[test]
fn initializer_entry_whole_callable_result_is_not_its_invocation_result() {
    let (mut module, helper) = bare(DefinitionKind::Closure, 0);
    let root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        SourceAnchor::Synthetic,
    );
    let initializer = module.definitions.push(MonoCatDefinition {
        name: "initializer_produces_callable".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 2,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let source = initializer_entry_derive(module);
    let table = &source.module().callable_signatures;
    let entry = source.initializer_entry(initializer).unwrap();
    let expected = SemanticType::Callable {
        domain: SemanticBox::new(SemanticType::Unit),
        codomain: SemanticBox::new(SemanticType::I64),
    };
    assert_eq!(decoded(table, entry.input()), SemanticType::Unit);
    assert_eq!(decoded(table, entry.output()), expected);
    assert_eq!(entry.source_arity(), 2);
    assert!(table.by_definition[initializer].is_none());
    assert!(source.initializer_entry(helper).is_none());
    let invocation = table
        .semantic(table.by_definition[helper].unwrap())
        .unwrap();
    assert_eq!(decoded(table, invocation.codomain), SemanticType::I64);
    assert_eq!(invocation.result_ownership, OwnershipConvention::Trivial);
    assert!(
        review_probe_logical_parameters(source.module(), helper)
            .unwrap()
            .is_empty()
    );
    review_probe_initializer_entry_predecessors(source.module(), initializer, Some(helper))
        .unwrap();

    let mut changed = source.module().clone();
    let duplicate = materialize_semantic_object(
        &mut changed.callable_signatures,
        expected,
        &mut HashMap::new(),
    )
    .unwrap();
    assert_ne!(duplicate, entry.output());
    changed.callable_signatures.outputs_by_definition[initializer] = Some(duplicate);
    assert!(initializer_entry_parts(&changed, initializer).is_some());
    let SemanticObject::Callable(duplicate_protocol) =
        changed.callable_signatures.objects[duplicate]
    else {
        panic!("duplicate complete callable result")
    };
    let original_protocol = table.by_definition[helper].unwrap();
    assert_ne!(duplicate_protocol, original_protocol);
    changed.callable_signatures.entries[duplicate_protocol] =
        crate::pcg::callable_signature::CallableSignatureState::Reserved { definition: None };
    assert!(initializer_entry_parts(&changed, initializer).is_none());
}

#[test]
fn initializer_entry_selected_predecessors_retain_uncalled_entry() {
    let (source, initializer) = initializer_entry_scalar(3);
    review_probe_initializer_entry_predecessors(source.module(), initializer, None).unwrap();
}

#[test]
fn initializer_entry_wrong_kind_and_absent_owner_do_not_fall_back_to_callable_authority() {
    let (module, function) = bare(DefinitionKind::Function, 0);
    let source = initializer_entry_derive(module);
    assert!(source.module().callable_signatures.by_definition[function].is_some());
    assert!(source.initializer_entry(function).is_none());
    assert!(source.initializer_entry(DefId::from_u32(9999)).is_none());
    let (mut changed, initializer) = bare(DefinitionKind::GlobalInitializer, 0);
    assert!(initializer_entry_parts(&changed, initializer).is_none());
    changed.definitions[initializer].kind = DefinitionKind::Closure;
    assert!(initializer_entry_parts(&changed, initializer).is_none());
}

#[test]
fn initializer_entry_missing_dangling_and_non_unit_facts_reject_before_sealing() {
    let (original, structures, definition) = initializer_entry_scalar_fixture();
    assert!(initializer_entry_validate_fixture(original.clone(), structures.clone()).is_ok());
    for mutation in 0..7 {
        let mut module = original.clone();
        let root = module.definitions[definition].root;
        let signature = module.node_semantic_signatures[root].unwrap();
        match mutation {
            0 => module.callable_signatures.outputs_by_definition[definition] = None,
            1 => module.node_semantic_signatures[root] = None,
            2 => module.definitions[definition].root = MonoCatId::from_u32(9999),
            3 => {
                module.callable_signatures.outputs_by_definition[definition] =
                    Some(SemanticObjectId::from_u32(9999))
            }
            4 => {
                module.node_semantic_signatures[root]
                    .as_mut()
                    .unwrap()
                    .source = signature.target
            }
            5 => {
                module.node_semantic_signatures[root]
                    .as_mut()
                    .unwrap()
                    .source = SemanticObjectId::from_u32(9999)
            }
            6 => {
                module.node_semantic_signatures[root]
                    .as_mut()
                    .unwrap()
                    .target = SemanticObjectId::from_u32(9999)
            }
            _ => unreachable!(),
        }
        assert!(
            initializer_entry_parts(&module, definition).is_none(),
            "mutation {mutation}"
        );
        assert!(
            validate_derived_postconditions(&module, &structures).is_err(),
            "producer postcondition {mutation}"
        );
        assert!(
            initializer_entry_validate_fixture(module, structures.clone()).is_err(),
            "fixture postcondition {mutation}"
        );
    }
}

#[test]
fn initializer_entry_same_size_output_association_cannot_hide_behind_missing_callable_map() {
    let (mut module, structures, definition) = initializer_entry_scalar_fixture();
    let root = module.definitions[definition].root;
    let original_len = module
        .callable_signatures
        .outputs_by_definition
        .iter()
        .count();
    let unit = module.node_semantic_signatures[root].unwrap().source;
    module.callable_signatures.outputs_by_definition[definition] = Some(unit);
    assert_eq!(
        module
            .callable_signatures
            .outputs_by_definition
            .iter()
            .count(),
        original_len
    );
    assert!(module.callable_signatures.by_definition[definition].is_none());
    assert!(matches!(
        initializer_entry_validate_fixture(module, structures),
        Err(ExistingSemanticSignatureError::InvalidInitializerEntry(id)) if id == definition
    ));
}

#[test]
fn initializer_entry_same_size_root_association_rejects_even_with_equal_physical_signatures() {
    let (mut module, definition) = bare(DefinitionKind::GlobalInitializer, 0);
    let unit_root = module
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let other = module.definitions.push(MonoCatDefinition {
        name: "unrelated_initializer".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 0,
        root: unit_root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let source = initializer_entry_derive(module);
    assert!(source.initializer_entry(definition).is_some());
    assert!(source.initializer_entry(other).is_some());
    let mut changed = source.module().clone();
    let definitions = changed.definitions.len();
    let nodes = changed.graph.nodes.len();
    changed.definitions[definition].root = unit_root;
    // Give the inconsistent owner the valid root's exact physical signature:
    // only the retained whole semantic output exposes the wrong association.
    for (_, data) in changed.definitions.iter_mut() {
        data.signature = changed.node_signatures[data.root].clone();
    }
    assert_eq!(changed.definitions.len(), definitions);
    assert_eq!(changed.graph.nodes.len(), nodes);
    assert!(initializer_entry_parts(&changed, definition).is_none());
    assert!(initializer_entry_parts(&changed, other).is_some());
    assert!(matches!(
        initializer_entry_validate_fixture(changed, source.structures().clone()),
        Err(ExistingSemanticSignatureError::InvalidInitializerEntry(id)) if id == definition
    ));
}

#[test]
fn initializer_entry_equal_content_distinct_ids_seal_without_rewriting_source_facts() {
    let (mut module, structures, definition) = initializer_entry_scalar_fixture();
    let original = module.callable_signatures.outputs_by_definition[definition].unwrap();
    let duplicate = module.callable_signatures.objects.push(SemanticObject::I64);
    assert_ne!(original, duplicate);
    module.callable_signatures.outputs_by_definition[definition] = Some(duplicate);
    let source = initializer_entry_validate_fixture(module, structures).unwrap();
    let entry = source.initializer_entry(definition).unwrap();
    assert_eq!(entry.output(), duplicate);
    let root_output = source.module().node_semantic_signatures[entry.root()]
        .unwrap()
        .target;
    assert_ne!(root_output, duplicate);
    assert_eq!(
        decoded(&source.module().callable_signatures, root_output),
        SemanticType::I64
    );
}

#[test]
fn initializer_entry_nested_result_preserves_order_and_rejects_reassociation() {
    let (mut module, definition) = bare(DefinitionKind::GlobalInitializer, 0);
    let scalar = module.definitions[definition].root;
    let unit = module
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let root = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: scalar,
            right: unit,
        },
        SourceAnchor::Synthetic,
    );
    module.definitions[definition].root = root;
    let source = initializer_entry_derive(module);
    let entry = source.initializer_entry(definition).unwrap();
    assert_eq!(
        decoded(&source.module().callable_signatures, entry.output()),
        product(SemanticType::I64, SemanticType::Unit)
    );
    let mut changed = source.module().clone();
    let output = entry.output();
    let root_output = changed.node_semantic_signatures[root].unwrap().target;
    assert_ne!(output, root_output);
    let object_count = changed.callable_signatures.objects.len();
    let SemanticObject::Product(children) = &mut changed.callable_signatures.objects[output] else {
        panic!("whole product output")
    };
    children.swap(0, 1);
    assert_eq!(changed.callable_signatures.objects.len(), object_count);
    assert!(initializer_entry_parts(&changed, definition).is_none());
    assert_eq!(
        decoded(&source.module().callable_signatures, entry.output()),
        product(SemanticType::I64, SemanticType::Unit)
    );
}

#[test]
fn initializer_entry_structural_equality_checks_nested_references_and_cycles() {
    let (mut module, structures, definition) = initializer_entry_scalar_fixture();
    let root = module.definitions[definition].root;
    let cyclic = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    module.callable_signatures.objects[cyclic] =
        SemanticObject::Product(smallvec::smallvec![cyclic]);
    module.node_semantic_signatures[root]
        .as_mut()
        .unwrap()
        .target = cyclic;
    module.callable_signatures.outputs_by_definition[definition] = Some(cyclic);
    assert!(initializer_entry_parts(&module, definition).is_none());
    assert!(matches!(
        initializer_entry_validate_fixture(module.clone(), structures.clone()),
        Err(ExistingSemanticSignatureError::InvalidInitializerEntry(id)) if id == definition
    ));
    module.callable_signatures.objects[cyclic] =
        SemanticObject::Sum(smallvec::smallvec![SemanticObjectId::from_u32(9999)]);
    assert!(initializer_entry_parts(&module, definition).is_none());
    assert!(initializer_entry_validate_fixture(module, structures).is_err());
}

#[test]
fn initializer_entry_borrow_clone_and_fixture_revalidation_preserve_the_source_relationship() {
    let (module, structures, definition) = initializer_entry_scalar_fixture();
    let source = initializer_entry_validate_fixture(module, structures).unwrap();
    let clone = source.clone();
    let first = source.initializer_entry(definition).unwrap();
    let second = clone.initializer_entry(definition).unwrap();
    assert!(std::ptr::eq(first.source(), &source));
    assert!(std::ptr::eq(second.source(), &clone));
    assert!(!std::ptr::eq(first.source(), second.source()));
    assert_eq!(
        (
            first.root(),
            first.input(),
            first.output(),
            first.source_arity()
        ),
        (
            second.root(),
            second.input(),
            second.output(),
            second.source_arity()
        )
    );
    let resealed =
        initializer_entry_validate_fixture(clone.module().clone(), clone.structures().clone())
            .unwrap();
    let third = resealed.initializer_entry(definition).unwrap();
    assert_eq!(
        (
            first.root(),
            first.input(),
            first.output(),
            first.source_arity()
        ),
        (
            third.root(),
            third.input(),
            third.output(),
            third.source_arity()
        )
    );
    let before = &source.module().callable_signatures;
    let after = &resealed.module().callable_signatures;
    assert_eq!(
        before.outputs_by_definition.default_value(),
        after.outputs_by_definition.default_value()
    );
    assert!(
        before
            .outputs_by_definition
            .iter()
            .eq(after.outputs_by_definition.iter())
    );
    assert_eq!(
        before.by_definition.default_value(),
        after.by_definition.default_value()
    );
    assert!(before.by_definition.iter().eq(after.by_definition.iter()));
}

// Additive fragment for the existing cfg(test) semantic_entry_review_probes
// module. These exercise the early structural comparator, not a raw sealing
// hook, stable successor, or physical ABI validity claim.

#[test]
fn initializer_entry_structural_shared_dag_reuses_completed_pairs() {
    let mut table = CallableSignatureTable::new();
    let left_i64 = table.objects.push(SemanticObject::I64);
    let left_bool = table.objects.push(SemanticObject::Bool);
    let right_i64 = table.objects.push(SemanticObject::I64);
    let right_bool = table.objects.push(SemanticObject::Bool);
    let left_shared = table
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            left_i64, left_bool
        ]));
    let right_shared = table
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            right_i64, right_bool
        ]));
    let left = table.objects.push(SemanticObject::Sum(smallvec::smallvec![
        left_shared,
        left_shared
    ]));
    let right = table.objects.push(SemanticObject::Sum(smallvec::smallvec![
        right_shared,
        right_shared
    ]));
    assert_ne!(left_shared, right_shared);
    assert!(semantic_objects_match(&table, left, right));
    assert!(semantic_objects_match(&table, right, left));

    // Sharing itself is not semantic identity: a duplicate but unshared branch
    // is equal, while one differently ordered branch must still be visited.
    let duplicate = table
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            right_i64, right_bool
        ]));
    table.objects[right] = SemanticObject::Sum(smallvec::smallvec![right_shared, duplicate]);
    assert!(semantic_objects_match(&table, left, right));
    table.objects[duplicate] = SemanticObject::Product(smallvec::smallvec![right_bool, right_i64]);
    assert!(!semantic_objects_match(&table, left, right));
}

fn initializer_entry_extra_callable_pair() -> (
    CallableSignatureTable,
    SemanticObjectId,
    SemanticObjectId,
    crate::pcg::ids::CallableEntrySignatureId,
    crate::pcg::ids::CallableEntrySignatureId,
) {
    let semantic = SemanticType::Callable {
        domain: SemanticBox::new(product(
            SemanticType::I64,
            SemanticType::Callable {
                domain: SemanticBox::new(SemanticType::Unit),
                codomain: SemanticBox::new(SemanticType::Bool),
            },
        )),
        codomain: SemanticBox::new(product(
            SemanticType::I64,
            SemanticType::Callable {
                domain: SemanticBox::new(SemanticType::I64),
                codomain: SemanticBox::new(SemanticType::Unit),
            },
        )),
    };
    let mut table = CallableSignatureTable::new();
    let left =
        materialize_semantic_object(&mut table, semantic.clone(), &mut HashMap::new()).unwrap();
    let right = materialize_semantic_object(&mut table, semantic, &mut HashMap::new()).unwrap();
    let SemanticObject::Callable(left_protocol) = table.objects[left] else {
        panic!("left complete callable")
    };
    let SemanticObject::Callable(right_protocol) = table.objects[right] else {
        panic!("right complete callable")
    };
    assert_ne!(left, right);
    assert_ne!(left_protocol, right_protocol);
    assert!(semantic_objects_match(&table, left, right));
    (table, left, right, left_protocol, right_protocol)
}

#[test]
fn initializer_entry_callable_equality_uses_effect_content_not_resolution_or_abi() {
    use crate::lir::ids::AbiSignatureId;
    use crate::pcg::callable_signature::{CallableSignatureState, EffectSignature};

    let (mut table, left, right, left_protocol, right_protocol) =
        initializer_entry_extra_callable_pair();
    let left_semantic = table.semantic(left_protocol).unwrap().clone();
    let mut right_semantic = table.semantic(right_protocol).unwrap().clone();
    let another_pure = table.effects.push(EffectSignature::Pure);
    assert_ne!(another_pure, left_semantic.effects);
    right_semantic.effects = another_pure;
    table.entries[right_protocol] = CallableSignatureState::Declared {
        semantic: right_semantic.clone(),
    };
    assert!(semantic_objects_match(&table, left, right));

    table.entries[right_protocol] = CallableSignatureState::Resolved {
        semantic: right_semantic.clone(),
        abi: AbiSignatureId::from_u32(11),
    };
    assert!(matches!(
        table.entries[left_protocol],
        CallableSignatureState::Declared { .. }
    ));
    assert!(semantic_objects_match(&table, left, right));
    assert!(semantic_objects_match(&table, right, left));

    table.entries[left_protocol] = CallableSignatureState::Resolved {
        semantic: left_semantic,
        abi: AbiSignatureId::from_u32(12),
    };
    assert_ne!(
        table.abi(left_protocol).unwrap(),
        table.abi(right_protocol).unwrap()
    );
    assert!(semantic_objects_match(&table, left, right));
    table.entries[right_protocol] = CallableSignatureState::Resolved {
        semantic: right_semantic,
        abi: AbiSignatureId::from_u32(99),
    };
    assert!(semantic_objects_match(&table, left, right));
}

#[test]
fn initializer_entry_callable_equality_rejects_each_ownership_difference() {
    use crate::pcg::callable_signature::CallableSignatureState;

    let (table, left, right, left_protocol, right_protocol) =
        initializer_entry_extra_callable_pair();
    for protocol in [left_protocol, right_protocol] {
        for parameter_position in [true, false] {
            let mut changed = table.clone();
            let mut semantic = changed.semantic(protocol).unwrap().clone();
            let mode = if parameter_position {
                &mut semantic.parameter_ownership
            } else {
                &mut semantic.result_ownership
            };
            assert_ne!(*mode, OwnershipConvention::Borrowed);
            *mode = OwnershipConvention::Borrowed;
            changed.entries[protocol] = CallableSignatureState::Declared { semantic };
            assert!(!semantic_objects_match(&changed, left, right));
            assert!(!semantic_objects_match(&changed, right, left));
        }
    }
}

#[test]
fn initializer_entry_callable_equality_rejects_dangling_effect_even_for_same_object() {
    use crate::pcg::callable_signature::CallableSignatureState;
    use crate::pcg::ids::EffectSignatureId;

    let (table, left, right, left_protocol, right_protocol) =
        initializer_entry_extra_callable_pair();
    for (object, protocol) in [(left, left_protocol), (right, right_protocol)] {
        let mut changed = table.clone();
        let mut semantic = changed.semantic(protocol).unwrap().clone();
        semantic.effects = EffectSignatureId::from_u32(9999);
        assert!(changed.effects.get(semantic.effects).is_none());
        changed.entries[protocol] = CallableSignatureState::Declared { semantic };
        assert!(!semantic_objects_match(&changed, left, right));
        assert!(!semantic_objects_match(&changed, right, left));
        assert!(!semantic_objects_match(&changed, object, object));
    }
}

#[test]
fn initializer_entry_callable_equality_visits_nested_domain_and_codomain() {
    use crate::pcg::callable_signature::CallableSignatureState;

    let (table, left, right, _, right_protocol) = initializer_entry_extra_callable_pair();
    let outer = table.semantic(right_protocol).unwrap().clone();
    for branch in [outer.domain, outer.codomain] {
        let SemanticObject::Product(fields) = &table.objects[branch] else {
            panic!("outer callable preserves whole product")
        };
        let SemanticObject::Callable(nested_protocol) = table.objects[fields[1]] else {
            panic!("nested callable field")
        };
        for domain_position in [true, false] {
            let mut changed = table.clone();
            let mut nested = changed.semantic(nested_protocol).unwrap().clone();
            let field = if domain_position {
                &mut nested.domain
            } else {
                &mut nested.codomain
            };
            let replacement = if matches!(changed.objects[*field], SemanticObject::Bool) {
                SemanticObject::I64
            } else {
                SemanticObject::Bool
            };
            *field = changed.objects.push(replacement);
            changed.entries[nested_protocol] =
                CallableSignatureState::Declared { semantic: nested };
            assert_eq!(changed.semantic(right_protocol).unwrap(), &outer);
            assert!(!semantic_objects_match(&changed, left, right));
            assert!(!semantic_objects_match(&changed, right, left));
        }
    }
}

#[test]
fn initializer_entry_observed_real_producer_matches_sealed_local_facts() {
    let (source, definition) = initializer_entry_scalar(3);
    let sealed = source.initializer_entry(definition).unwrap();
    let mut charged = [0usize; 4];
    let facts =
        checked_initializer_entry_facts_observed(source.module(), definition, |work, amount| {
            let slot = match work {
                InitializerEntryObservationWorkV1::RecordVisit => 0,
                InitializerEntryObservationWorkV1::Comparison => 1,
                InitializerEntryObservationWorkV1::WorkspaceMutation => 2,
                InitializerEntryObservationWorkV1::WorkspaceReservation => 3,
            };
            charged[slot] += amount;
            Ok::<(), ()>(())
        })
        .unwrap()
        .unwrap();

    assert!(std::ptr::eq(facts.module(), source.module()));
    assert_eq!(facts.definition(), sealed.definition());
    assert_eq!(facts.root(), sealed.root());
    assert_eq!(facts.input(), sealed.input());
    assert_eq!(facts.output(), sealed.output());
    assert_eq!(facts.source_arity(), sealed.source_arity());
    assert!(charged.into_iter().all(|amount| amount > 0));
}

#[test]
fn initializer_entry_observed_comparator_preserves_callable_effect_content_work() {
    let (table, left, right, _, _) = initializer_entry_extra_callable_pair();
    let mut effect_and_ownership_comparisons = 0usize;
    let observed = semantic_objects_match_observed(&table, left, right, |work, amount| {
        if work == InitializerEntryObservationWorkV1::Comparison && amount == 3 {
            effect_and_ownership_comparisons += 1;
        }
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(observed, semantic_objects_match(&table, left, right));
    assert!(observed);
    assert!(effect_and_ownership_comparisons > 0);

    let mut denied = false;
    let interrupted = semantic_objects_match_observed(&table, left, right, |work, amount| {
        if !denied && work == InitializerEntryObservationWorkV1::Comparison && amount == 3 {
            denied = true;
            Err("effect comparison interrupted")
        } else {
            Ok(())
        }
    });
    assert_eq!(interrupted, Err("effect comparison interrupted"));
    assert!(denied);
    assert!(semantic_objects_match(&table, left, right));
}

#[test]
fn initializer_entry_observer_failures_stay_errors_across_retries() {
    fn exercise(module: &MonoCatModule, definition: DefId) {
        let mut events = Vec::new();
        let original =
            checked_initializer_entry_facts_observed(module, definition, |work, amount| {
                events.push((work, amount));
                Ok::<(), ()>(())
            })
            .unwrap()
            .unwrap();
        for work in [
            InitializerEntryObservationWorkV1::RecordVisit,
            InitializerEntryObservationWorkV1::Comparison,
            InitializerEntryObservationWorkV1::WorkspaceReservation,
            InitializerEntryObservationWorkV1::WorkspaceMutation,
        ] {
            assert!(events.iter().any(|(observed, _)| *observed == work));
        }
        for denied_ordinal in 0..events.len() {
            let mut prefix = Vec::new();
            let result =
                checked_initializer_entry_facts_observed(module, definition, |work, amount| {
                    prefix.push((work, amount));
                    if prefix.len() - 1 == denied_ordinal {
                        Err((denied_ordinal, work, amount))
                    } else {
                        Ok(())
                    }
                });
            match result {
                Err(value) => assert_eq!(
                    value,
                    (
                        denied_ordinal,
                        events[denied_ordinal].0,
                        events[denied_ordinal].1
                    )
                ),
                Ok(None) => panic!("observer interruption became an invalid entry"),
                Ok(Some(_)) => panic!("observer interruption was ignored"),
            }
            assert_eq!(prefix, events[..=denied_ordinal]);
            let mut retried_events = Vec::new();
            let retry =
                checked_initializer_entry_facts_observed(module, definition, |work, amount| {
                    retried_events.push((work, amount));
                    Ok::<(), ()>(())
                })
                .unwrap()
                .unwrap();
            assert_eq!(retried_events, events);
            assert!(std::ptr::eq(retry.module(), module));
            assert_eq!(
                (
                    retry.definition(),
                    retry.root(),
                    retry.input(),
                    retry.output(),
                    retry.source_arity()
                ),
                (
                    original.definition(),
                    original.root(),
                    original.input(),
                    original.output(),
                    original.source_arity()
                )
            );
        }
        assert!(matches!(
            checked_initializer_entry_facts_observed(module, DefId::from_u32(9999), |_, _| Ok::<
                (),
                (),
            >(
                ()
            )),
            Ok(None)
        ));
    }
    let (scalar, definition) = initializer_entry_scalar(1);
    exercise(scalar.module(), definition);
    let (mut module, helper) = bare(DefinitionKind::Closure, 0);
    let root = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        SourceAnchor::Synthetic,
    );
    let initializer = module.definitions.push(MonoCatDefinition {
        name: "observed_callable_initializer".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 2,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let callable = initializer_entry_derive(module);
    exercise(callable.module(), initializer);
}
