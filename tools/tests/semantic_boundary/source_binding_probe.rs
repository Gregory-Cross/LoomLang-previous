//! Normal-library observations of two fixed textual binding cases.
//! Local BoundIds are observations, never persistent semantic identities.
use Loom::parser::lexer::Lexer;
use Loom::parser::parser::Parser;
use Loom::pcg::arena::BoundGraph;
use Loom::pcg::bound_node::BoundNode;
use Loom::pcg::ids::BoundId;
use Loom::pcg::phases::binding::BindingResolver;
use Loom::pcg::types::{DelimiterPair, Intrinsic};
use std::path::PathBuf;

struct Edge {
    root: usize,
    parameter: BoundId,
    occurrence: BoundId,
    target: BoundId,
}

fn parameter_and_body(graph: &BoundGraph, root: BoundId) -> (BoundId, BoundId) {
    let Some(BoundNode::Lambda {
        params,
        body,
        captures,
        ..
    }) = graph.get_node(root)
    else {
        panic!("fixture root must be a lambda");
    };
    assert_eq!(params.len(), 1, "fixture must have exactly one parameter");
    assert!(
        captures.is_empty(),
        "fixture must not capture another binder"
    );
    let parameter = params[0];
    // Check fixture spelling only after selecting the binder by the lambda edge.
    // No name lookup is used to recover binding authority.
    assert!(matches!(graph.get_node(parameter), Some(BoundNode::Binder(name)) if name == "x"));
    (parameter, *body)
}

fn binary_structure(
    graph: &BoundGraph,
    node: BoundId,
    intrinsic: Intrinsic,
    structures: &mut usize,
) -> (BoundId, BoundId) {
    let Some(BoundNode::Structure {
        head,
        delim,
        body,
        type_params,
    }) = graph.get_node(node)
    else {
        panic!("fixture body must retain the expected binary structure");
    };
    assert!(matches!(delim, DelimiterPair::Brace));
    assert!(type_params.is_empty());
    assert_eq!(body.len(), 2);
    assert!(matches!(graph.get_node(*head), Some(BoundNode::HIR(actual)) if *actual == intrinsic));
    *structures += 1;
    (body[0], body[1])
}

fn variable_edge(graph: &BoundGraph, root: usize, parameter: BoundId, occurrence: BoundId) -> Edge {
    let Some(BoundNode::Variable(target)) = graph.get_node(occurrence) else {
        panic!("fixture occurrence must be a real bound variable");
    };
    assert_eq!(
        *target, parameter,
        "occurrence must target its own lambda parameter"
    );
    assert_ne!(
        occurrence, parameter,
        "binder and variable must be separate nodes"
    );
    Edge {
        root,
        parameter,
        occurrence,
        target: *target,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 || !matches!(args[2].as_str(), "double-plus-one" | "distinct") {
        return Err("expected source_binding_probe FILE.loom double-plus-one|distinct".into());
    }
    let path = PathBuf::from(&args[1]).canonicalize()?;
    let text = std::fs::read_to_string(&path)?;
    let tokens = Lexer::lex(&text).map_err(|errors| format!("lexing failed: {errors:?}"))?;
    let surface = Parser::new_with_file(tokens, path)
        .parse_to_pcg_instance()
        .map_err(|errors| format!("parsing failed: {errors:?}"))?;
    let graph = BindingResolver::resolve(&surface)?;
    let mode = &args[2];
    let mut structures = 0;
    let mut edges = Vec::new();
    let case_id;
    if mode == "double-plus-one" {
        case_id = "EX-SOURCE-BINDING.1";
        assert_eq!(graph.roots.len(), 1);
        let (parameter, body) = parameter_and_body(&graph, graph.roots[0]);
        let (multiply, one) =
            binary_structure(&graph, body, Intrinsic::AddChecked, &mut structures);
        let (occurrence, two) =
            binary_structure(&graph, multiply, Intrinsic::MulChecked, &mut structures);
        assert!(matches!(graph.get_node(one), Some(BoundNode::Literal(value)) if value == "1"));
        assert!(matches!(graph.get_node(two), Some(BoundNode::Literal(value)) if value == "2"));
        edges.push(variable_edge(&graph, 0, parameter, occurrence));
    } else {
        case_id = "EX-SOURCE-BINDING.2";
        assert_eq!(graph.roots.len(), 2);
        for (ordinal, root) in graph.roots.iter().enumerate() {
            let (parameter, occurrence) = parameter_and_body(&graph, *root);
            edges.push(variable_edge(&graph, ordinal, parameter, occurrence));
        }
        assert_ne!(
            edges[0].parameter, edges[1].parameter,
            "same spelling cannot merge lexical binders"
        );
        assert_ne!(edges[0].occurrence, edges[1].occurrence);
    }
    assert!(!edges.is_empty());
    // Only fixed schema text, numeric counters and BoundId Debug tokens enter JSON.
    let edge_json = edges.iter().map(|edge| {
        format!(
            "{{\"root\":{},\"parameter\":\"{:?}\",\"occurrence\":\"{:?}\",\"target\":\"{:?}\"}}",
            edge.root, edge.parameter, edge.occurrence, edge.target,
        )
    }).collect::<Vec<_>>().join(",");
    println!(
        "{{\"schema\":\"loom.source-binding-observations.v1\",\"case_id\":\"{case_id}\",\"mode\":\"{mode}\",\"boundary\":\"BoundGraph\",\"roots\":{},\"structures\":{structures},\"occurrences\":{},\"edges\":[{edge_json}]}}",
        graph.roots.len(),
        edges.len(),
    );
    Ok(())
}
