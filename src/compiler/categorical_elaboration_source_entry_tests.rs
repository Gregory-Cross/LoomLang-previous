use super::*;
use crate::compiler::monomorphization::Monomorphizer;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::phases::tco_detector::detect_tail_calls;
use crate::pcg::source_identity::{
    BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
    SourceRootDeclarationOriginV1,
};
use crate::pcg::types::{DelimiterPair, EscapeAnalysis};
use crate::structure_graph::StructureGraph;

fn add(graph: &mut BoundGraph, node: BoundNode) -> BoundId {
    graph.add_node(node, SourceAnchor::Synthetic)
}

fn declared_root(graph: &mut BoundGraph, name: &str, arity: usize) -> (BoundId, Vec<BoundId>) {
    let context = graph.source_identity_context.get_or_insert_with(|| {
        SourceCompilationIdentityContextV1::new(
            vec!["EI80Producer".into()],
            vec!["entry".into()],
            vec![],
        )
        .unwrap()
    });
    let source = SourceRootDeclarationOriginV1::named_root(
        context,
        context.entry_unit().clone(),
        name.into(),
    )
    .unwrap();
    let authority = BoundRootDeclarationAuthorityV1::bind(context, source, arity).unwrap();
    let root = add(graph, BoundNode::Literal("placeholder".into()));
    graph.mark_as_root(root);
    graph.source_root_authorities.insert(root, authority);
    graph.source_authority_required_roots.insert(root);
    let parameters = (0..arity)
        .map(|ordinal| add(graph, BoundNode::Binder(format!("p{ordinal}"))))
        .collect();
    (root, parameters)
}

fn define(
    graph: &mut BoundGraph,
    root: BoundId,
    name: &str,
    parameters: &[BoundId],
    body: BoundId,
    recursive: bool,
    tail: bool,
) {
    graph.nodes[root] = BoundNode::Lambda {
        name: Some(name.into()),
        params: parameters.iter().copied().collect(),
        body,
        captures: SmallVec::new(),
        escape_info: EscapeAnalysis::NotAnalyzed,
        is_recursive: recursive,
        is_tail_recursive: tail,
        is_pure: true,
    };
}

fn call(graph: &mut BoundGraph, binder: BoundId, actuals: &[BoundId]) -> BoundId {
    let head = add(graph, BoundNode::Variable(binder));
    add(
        graph,
        BoundNode::Structure {
            head,
            delim: DelimiterPair::Brace,
            body: actuals.iter().copied().collect(),
            type_params: SmallVec::new(),
        },
    )
}

fn literal(graph: &mut BoundGraph, value: &str) -> BoundId {
    add(graph, BoundNode::Literal(value.into()))
}

#[test]
fn declared_full_and_external_let_partial_preserve_exact_unary_stages() {
    let mut graph = BoundGraph::new();
    let (target, parameters) = declared_root(&mut graph, "T", 3);
    // Changed first argument is independently present; it is not the old p0.
    let ten = literal(&mut graph, "10");
    let two = literal(&mut graph, "2");
    let three = literal(&mut graph, "3");
    let full = call(&mut graph, target, &[ten, two, three]);
    define(&mut graph, target, "T", &parameters, full, true, true);

    let (main, main_parameters) = declared_root(&mut graph, "main", 0);
    let prefix = call(&mut graph, target, &[ten]);
    let q = add(&mut graph, BoundNode::Binder("q".into()));
    let residual = call(&mut graph, q, &[two, three]);
    let binding = add(
        &mut graph,
        BoundNode::Let {
            pattern: q,
            value: prefix,
            body: residual,
        },
    );
    // Binding initially flags every named function recursive, including main.
    define(
        &mut graph,
        main,
        "main",
        &main_parameters,
        binding,
        true,
        false,
    );

    // This hand-built fixture owns one Let occurrence in main. Declare its
    // census and coordinate explicitly; production does not infer missing rows.
    let old_authority = graph.source_root_authorities[&main].clone();
    let authority = BoundRootDeclarationAuthorityV1::bind_with_generated_forms(
        graph.source_identity_context.as_ref().unwrap(),
        old_authority.source().clone(),
        usize::from(old_authority.logical_parameter_count()),
        1,
        &[],
    )
    .unwrap();
    graph.source_root_authorities.insert(main, authority);
    assert_eq!(
        graph.generated_form_coordinates.insert(
            binding,
            crate::pcg::source_entry::GeneratedFormCoordinateV1::Let { ordinal: 0 }
        ),
        None
    );

    let cat = elaborate(&graph).unwrap();
    assert_eq!(cat.source_entries.len(), 1);
    let entry = cat.source_entries.values().next().unwrap();
    assert_eq!(entry.source_binder, target);
    assert_eq!(entry.realization, SourceEntryRealizationV1::CurriedStages);
    assert_eq!(entry.parameter_binders.as_ref(), parameters.as_slice());
    assert_eq!(entry.stages.len(), 3);
    for (ordinal, stage) in entry.stages.iter().enumerate() {
        assert_eq!(stage.applied_parameters.as_ref(), &parameters[..ordinal]);
        assert!(
            matches!(cat.get_node(stage.construction), Some(CatNode::Curry { func, captures })
            if *func == stage.helper && captures.as_slice() == &parameters[..ordinal])
        );
    }
    assert!(
        !cat.nodes
            .values()
            .any(|node| matches!(node, CatNode::CurrentClosure | CatNode::Iterate { .. }))
    );
    assert_eq!(cat.source_entry_references.len(), 2);
    assert!(
        cat.source_entry_references
            .values()
            .all(|root| *root == entry.root)
    );

    let applications = &cat.source_applications;
    assert_eq!(applications.len(), 3);
    for (source, expected) in [
        (full, &["10", "2", "3"][..]),
        (prefix, &["10"][..]),
        (residual, &["2", "3"][..]),
    ] {
        let application = applications
            .iter()
            .find(|row| row.source == source)
            .unwrap();
        assert_eq!(application.actuals.len(), expected.len());
        assert_eq!(application.stage_calls.len(), expected.len());
        let mut previous = application.reference;
        for ((actual, stage), expected) in application
            .actuals
            .iter()
            .zip(application.stage_calls.iter())
            .zip(expected)
        {
            assert!(
                matches!(cat.get_node(*actual), Some(CatNode::Constant(value)) if value.as_str() == *expected)
            );
            assert!(
                matches!(cat.get_node(*stage), Some(CatNode::Eval { closure, arguments })
                if *closure == previous && arguments.as_slice() == [*actual])
            );
            assert_eq!(cat.application_argument_counts[*stage], Some(1));
            previous = *stage;
        }
    }
    let transport = &cat.generated_let_bindings[0];
    let residual_application = applications
        .iter()
        .find(|row| row.source == residual)
        .unwrap();
    assert_eq!(transport.source_owner, main);
    assert_eq!(residual_application.source_owner, main);
    assert_eq!(transport.binder, q);
    assert_eq!(transport.uses.as_ref(), &[residual_application.reference]);
    assert_eq!(transport.parameter_ordinal, 0);
    assert_eq!(transport.occurrence, 0);
    assert!(cat.nested_closure_layers.is_empty());
    assert!(
        matches!(cat.get_node(transport.invocation), Some(CatNode::Eval { closure, arguments })
        if *closure == transport.construction && arguments.as_slice() == [transport.value])
    );

    let mono = Monomorphizer::new()
        .monomorphize(&cat, StructureGraph::new())
        .unwrap();
    let module = mono.module();
    assert_eq!(module.source_root_binders.len(), 2);
    assert_eq!(module.source_applications.len(), 3);
    assert_eq!(module.generated_let_bindings.len(), 1);
    assert_eq!(module.generated_let_bindings[0].occurrence, 0);
    assert!(module.nested_closure_layers.is_empty());
    let mono_entry = module.source_entries.values().next().unwrap();
    for stage in &mono_entry.stages {
        assert!(
            matches!(module.graph.get_node(stage.construction), Some(MonoCatNode::CatCurry { func, .. })
            if *func == stage.helper)
        );
    }
    let residual = module
        .source_applications
        .iter()
        .find(|row| row.source == residual)
        .unwrap();
    assert_eq!(
        module.generated_let_bindings[0].uses.as_ref(),
        &[residual.reference]
    );
    assert_eq!(residual.actuals.len(), 2);
    assert_eq!(residual.stage_calls.len(), 2);
}

#[test]
fn same_spelling_input_binder_does_not_gain_selected_residual_authority() {
    let mut graph = BoundGraph::new();
    let (target, parameters) = declared_root(&mut graph, "T", 3);
    let answer = literal(&mut graph, "7");
    define(&mut graph, target, "T", &parameters, answer, true, false);
    let (main, main_parameters) = declared_root(&mut graph, "main", 1);
    graph.nodes[main_parameters[0]] = BoundNode::Binder("T".into());
    let first = literal(&mut graph, "1");
    let second = literal(&mut graph, "2");
    let input_call = call(&mut graph, main_parameters[0], &[first, second]);
    define(
        &mut graph,
        main,
        "main",
        &main_parameters,
        input_call,
        false,
        false,
    );
    let cat = elaborate(&graph).unwrap();
    assert!(cat.source_applications.is_empty());
    assert!(cat.source_entry_references.is_empty());
    assert!(cat.nodes.values().any(|node| matches!(node,
        CatNode::Eval { arguments, .. } if arguments.len() == 2)));
}

#[test]
fn selected_unary_iterate_requires_saturated_original_structure_operands() {
    for argument_count in [0, 1, 2] {
        let mut graph = BoundGraph::new();
        let (target, parameters) = declared_root(&mut graph, "T", 1);
        let value = literal(&mut graph, "8");
        let actuals = vec![value; argument_count];
        let body = call(&mut graph, target, &actuals);
        define(&mut graph, target, "T", &parameters, body, true, false);
        let detected = detect_tail_calls(&graph).unwrap();
        assert!(
            matches!(detected.get_node(target), Some(BoundNode::Lambda { is_tail_recursive, .. })
            if *is_tail_recursive == (argument_count == 1))
        );
        // A stale/manual optimization flag is not independent saturation proof.
        define(&mut graph, target, "T", &parameters, body, true, true);
        let cat = elaborate(&graph).unwrap();
        let entry = cat.source_entries.values().next().unwrap();
        if argument_count == 1 {
            assert_eq!(
                entry.realization,
                SourceEntryRealizationV1::SaturatedUnaryIterate
            );
            assert_eq!(cat.source_tail_transfers.len(), 1);
            let transfer = &cat.source_tail_transfers[0];
            assert_eq!(transfer.actuals.len(), 1);
            assert!(
                matches!(cat.get_node(transfer.actuals[0]), Some(CatNode::Constant(value)) if value == "8")
            );
            assert!(cat.source_applications.is_empty());
        } else {
            assert_eq!(entry.realization, SourceEntryRealizationV1::CurriedStages);
            assert!(cat.source_tail_transfers.is_empty());
            assert_eq!(cat.source_applications[0].actuals.len(), argument_count);
        }
    }
}

#[test]
fn selected_unmapped_association_is_rejected_instead_of_silently_dropped() {
    let mut graph = BoundGraph::new();
    let (target, parameters) = declared_root(&mut graph, "T", 2);
    let one = literal(&mut graph, "1");
    let body = call(&mut graph, target, &[one]);
    define(&mut graph, target, "T", &parameters, body, true, false);
    let mut cat = elaborate(&graph).unwrap();
    let unreachable = cat.add_node(CatNode::Unit, SourceAnchor::Synthetic);
    cat.source_applications[0].actuals = Box::new([unreachable]);
    let error = Monomorphizer::new()
        .monomorphize(&cat, StructureGraph::new())
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("selected source association has unmapped CatId")
    );
}
