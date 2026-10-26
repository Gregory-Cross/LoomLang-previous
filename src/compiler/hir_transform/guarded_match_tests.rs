//! Scope, hygiene and control-edge tests for the bounded A0 rewrite.
use super::*;
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::{bound_node::BoundNode, phases::binding::BindingResolver};

fn parse(text: &str) -> SurfaceGraph {
    Parser::new(Lexer::lex(text).unwrap())
        .parse_to_pcg_instance()
        .unwrap()
}

fn fixture(guard: &str, next: &str) -> SurfaceGraph {
    parse(&format!(
        "fn{{f, {{x}}, match{{x, case{{1, {guard}, 10}}, case{{{next}, 20}}, case{{_, 0}}}}}}"
    ))
}

fn match_body(graph: &SurfaceGraph) -> Vec<SurfaceId> {
    graph.nodes.values().find_map(|node| match node {
        SurfaceNode::Structure { head, body, .. }
            if matches!(&graph.nodes[*head], SurfaceNode::Atom(s) if s == "match") => Some(body.to_vec()),
        _ => None,
    }).unwrap()
}

fn case_parts(graph: &SurfaceGraph) -> Vec<SurfaceId> {
    let id = match_body(graph)[1];
    match &graph.nodes[id] {
        SurfaceNode::Structure { body, .. } => body.to_vec(),
        _ => unreachable!(),
    }
}

// Exercise the retained predecessor construction, without changing the source
// graph or introducing a production switch. S4 suppression excludes every
// literal arm; this is a structural test oracle, not a second admitted source.
fn predecessor_shape(graph: &SurfaceGraph) -> SurfaceGraph {
    let mut state = MatchTransform::new(graph);
    state
        .binders
        .extend(graph.nodes.values().filter_map(|n| match n {
            SurfaceNode::Atom(s) if is_literal(s) => Some(s.clone()),
            SurfaceNode::IntegerLiteral(literal) => {
                literal.checked_value().ok().map(|value| value.to_string())
            }
            _ => None,
        }));
    let mut output = SurfaceGraph::new();
    for &root in &graph.roots {
        let root = transform_recursive(graph, &mut output, &mut state, root).unwrap();
        output.mark_as_root(root);
    }
    output
}

fn unchanged(graph: &SurfaceGraph) {
    let actual = desugar_match(graph).unwrap();
    let previous = predecessor_shape(graph);
    assert_eq!(actual.roots, previous.roots);
    assert_eq!(
        actual.nodes.values().collect::<Vec<_>>(),
        previous.nodes.values().collect::<Vec<_>>()
    );
    assert_eq!(
        format!("{:?}", actual.provenance),
        format!("{:?}", previous.provenance)
    );
    assert!(
        !actual
            .nodes
            .values()
            .any(|n| matches!(n, SurfaceNode::HIR(Intrinsic::Neq)))
    );
}

#[test]
fn a0_guard_is_only_on_pattern_then_edge_and_false_binds_as_literals() {
    let graph = fixture("eq{div{10, sub{x, 2}}, 0}", "2");
    let lowered = desugar_match(&graph).unwrap();
    let old = predecessor_shape(&graph);
    assert_eq!(
        lowered.nodes.len(),
        old.nodes.len() + 4,
        "surface fallback was already shared"
    );
    let bound = BindingResolver::resolve(&lowered).unwrap();
    let BoundNode::Lambda { body, .. } = &bound.nodes[bound.roots[0]] else {
        panic!("function")
    };
    let BoundNode::If {
        condition,
        then_branch: selected,
        else_branch: fallback,
    } = &bound.nodes[*body]
    else {
        panic!("dispatch")
    };
    let BoundNode::If {
        condition: test,
        then_branch: guard,
        else_branch: never,
    } = &bound.nodes[*condition]
    else {
        panic!("short-circuit decision")
    };
    let primitive = |id, expected| {
        let BoundNode::Structure { head, body, .. } = &bound.nodes[id] else {
            panic!("primitive application")
        };
        assert_eq!(bound.nodes[*head], BoundNode::HIR(expected));
        body.clone()
    };
    primitive(*test, Intrinsic::Eq);
    primitive(*guard, Intrinsic::Eq);
    let operands = primitive(*never, Intrinsic::Neq);
    assert_eq!(operands.len(), 2);
    assert_ne!(operands[0], operands[1]);
    for operand in operands {
        assert_eq!(bound.nodes[operand], BoundNode::Literal("1".into()));
    }
    assert_eq!(bound.nodes[*selected], BoundNode::Literal("10".into()));
    assert!(matches!(bound.nodes[*fallback], BoundNode::If { .. }));
    // In the surface graph the outer fallback has exactly its one dispatch
    // parent; no condition edge can execute it while computing the guard.
    let SurfaceNode::Structure { body, .. } = &lowered.nodes[lowered.roots[0]] else {
        panic!()
    };
    let SurfaceNode::Structure { body, .. } = &lowered.nodes[body[2]] else {
        panic!()
    };
    let fallback = body[2];
    let mut incoming = 0;
    for node in lowered.nodes.values() {
        node.clone()
            .try_remap_children::<std::convert::Infallible>(|id| {
                incoming += usize::from(id == fallback);
                Ok(id)
            })
            .unwrap();
    }
    assert_eq!(incoming, 1);
}

#[test]
fn a0_out_of_scope_guards_and_successors_keep_complete_predecessor_shape() {
    for guard in [
        "helper{x}",
        "print{x}",
        "loom_panic{x}",
        "tuple_new{x, x}",
        "inl{x}",
        "let{t, add{x, 1}, eq{t, 2}}",
        "if{eq{x, 1}, eq{x, 1}, eq{x, 2}}",
        "match{x, case{0, eq{x, 1}}, case{_, eq{x, 2}}}",
    ] {
        unchanged(&fixture(guard, "2"));
    }
    unchanged(&fixture("eq{x, 1}", "_"));
    // Bare atoms and existing scalar primitives are inside the scope.
    for guard in ["flag", "eq{x, 1}", "and{eq{x, 1}, eq{x, 2}}"] {
        let graph = fixture(guard, "2");
        let output = desugar_match(&graph).unwrap();
        assert!(
            output
                .nodes
                .values()
                .any(|n| matches!(n, SurfaceNode::HIR(Intrinsic::Neq)))
        );
    }
}

#[test]
fn a0_malformed_string_and_out_of_range_patterns_keep_old_shape() {
    for spelling in ["\0STR:a", "-", "1-2", "99999999999999999999", ""] {
        let mut graph = fixture("eq{x, 1}", "2");
        let pattern = case_parts(&graph)[0];
        graph.nodes[pattern] = SurfaceNode::Atom(spelling.into());
        unchanged(&graph);
    }
}

#[test]
fn a0_all_current_binder_positions_block_numeral_capture() {
    for source in [
        "fn{1, {x}, x}",                    // predeclared root/self name
        "fn{outer, {x}, fn{1, {y}, y}}",    // nested self name
        "fn{unrelated, {1}, 1}",            // unrelated parameter
        "fn{unrelated, {x}, let{1, 5, x}}", // structured Let
    ] {
        let mut graph = fixture("eq{x, 1}", "2");
        let extra = parse(source);
        let offset = graph.nodes.len();
        for (id, node) in extra.nodes.iter() {
            let mut node = node.clone();
            node.try_remap_children::<std::convert::Infallible>(|child| {
                Ok(SurfaceId::new(child.index() + offset))
            })
            .unwrap();
            graph.add_node(node, extra.provenance[id].clone());
        }
        // Even unreachable declarations are scanned conservatively.
        assert!(MatchTransform::new(&graph).binders.contains("1"));
        unchanged(&graph);
    }
    let mut graph = fixture("eq{x, 1}", "2");
    let pattern = add_atom(&mut graph, "1", SourceAnchor::Synthetic);
    let value = add_atom(&mut graph, "5", SourceAnchor::Synthetic);
    graph.add_node(SurfaceNode::Let { pattern, value }, SourceAnchor::Synthetic);
    unchanged(&graph);
}

#[test]
fn a0_names_created_by_desugaring_keep_the_predecessor() {
    for text in [
        "fn{f, {x}, let{match{x, case{_, 1}}, 5, match{x, case{1, eq{x, 5}, 10}, case{2, 20}, case{_, 0}}}}",
        "fn{match{0, case{_, 1}}, {x}, match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{_, 0}}}",
        "fn{f, {match{0, case{_, 1}}}, match{1, case{1, eq{1, 1}, 10}, case{2, 20}, case{_, 0}}}",
        "fn{f, match{0, case{_, {1}}}, match{1, case{1, eq{1, 1}, 10}, case{2, 20}, case{_, 0}}}",
    ] {
        let graph = parse(text);
        assert!(!MatchTransform::new(&graph).hygiene_known);
        unchanged(&graph);
    }
    let mut graph = fixture("eq{x, 1}", "2");
    let non_atom = match_body(&graph)[1];
    let value = add_atom(&mut graph, "5", SourceAnchor::Synthetic);
    graph.add_node(
        SurfaceNode::Let {
            pattern: non_atom,
            value,
        },
        SourceAnchor::Synthetic,
    );
    unchanged(&graph);
    let mut graph = fixture("eq{x, 1}", "2");
    let head = match_body(&graph)[1];
    graph.add_node(
        SurfaceNode::Structure {
            head,
            body: smallvec::smallvec![],
            type_params: smallvec::smallvec![],
            delim: DelimiterPair::Brace,
        },
        SourceAnchor::Synthetic,
    );
    unchanged(&graph);
}

#[test]
fn a0_guard_scope_rejects_shared_cyclic_and_typed_parameter_graphs() {
    let mut graph = fixture("eq{x, 1}", "2");
    let guard = case_parts(&graph)[1];
    assert!(scalar_guard(&graph, guard));
    let original = graph.nodes[guard].clone();
    if let SurfaceNode::Structure { body, .. } = &mut graph.nodes[guard] {
        body[1] = body[0];
    }
    assert!(!scalar_guard(&graph, guard));
    if let SurfaceNode::Structure { body, .. } = &mut graph.nodes[guard] {
        body[0] = guard;
    }
    assert!(!scalar_guard(&graph, guard));
    graph.nodes[guard] = original;
    if let SurfaceNode::Structure { type_params, .. } = &mut graph.nodes[guard] {
        type_params.push("I64".into());
    }
    assert!(!scalar_guard(&graph, guard));
    unchanged(&graph);
}

#[test]
fn a0_false_intrinsic_cannot_be_captured_by_a_user_function() {
    let graph = parse(
        "fn{f, {x}, match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{_, 0}}}\nfn{neq, {x}, x}",
    );
    let output = desugar_match(&graph).unwrap();
    let bound = BindingResolver::resolve(&output).unwrap();
    assert_eq!(
        bound
            .nodes
            .values()
            .filter(|n| matches!(n, BoundNode::HIR(Intrinsic::Neq)))
            .count(),
        1
    );
}
