//! SOURCE: actual front-end regression controls for ordinary callable returns.
use super::elaborate;
use crate::compiler::hir_transform::desugar_match;
use crate::compiler::linker::Linker;
use crate::compiler::pipeline::{CompilationSession, CompilerPipeline};
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::arena::{BoundGraph, CatGraph};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::cat_node::CatNode;
use crate::pcg::phases::{binding::BindingResolver, flow::FlowAnalysis, tco_detector};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use serde_json::json;
use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/compiler/categorical_elaboration/fixtures/returned_callable")
        .join(format!("{name}.loom"))
}

fn source(name: &str) -> String {
    std::fs::read_to_string(path(name)).unwrap()
}

fn tail_graph(bound: &BoundGraph) -> BoundGraph {
    tco_detector::detect_tail_calls(&FlowAnalysis::analyze(bound).unwrap()).unwrap()
}

fn cat(name: &str) -> CatGraph {
    let parsed = Parser::parse_to_pcg(Lexer::lex(&source(name)).unwrap()).unwrap();
    let lowered = desugar_match(&parsed).unwrap();
    let bound = BindingResolver::resolve(&lowered).unwrap();
    elaborate(&tail_graph(&bound)).unwrap()
}

fn iterate_count(graph: &CatGraph) -> usize {
    graph
        .nodes
        .values()
        .filter(|node| matches!(node, CatNode::Iterate { .. }))
        .count()
}

fn returned_branch_tags(graph: &CatGraph) -> Vec<(bool, usize)> {
    graph
        .nodes
        .values()
        .filter_map(|node| {
            let CatNode::If { then_branch, .. } = node else {
                return None;
            };
            let Some(CatNode::Compose { outer, inner }) = graph.get_node(*then_branch) else {
                return None;
            };
            let Some(CatNode::Curry { captures, .. }) = graph.get_node(*inner) else {
                return None;
            };
            match graph.get_node(*outer) {
                Some(CatNode::Inl) => Some((true, captures.len())),
                Some(CatNode::Inr) => Some((false, captures.len())),
                _ => None,
            }
        })
        .collect()
}

fn require_exit(name: &str, captures: bool) {
    let graph = cat(name);
    assert_eq!(
        iterate_count(&graph),
        1,
        "fixture must retain its real Iterate"
    );
    let tags = returned_branch_tags(&graph);
    assert_eq!(
        tags.len(),
        1,
        "fixture must reach one ordinary returned callable"
    );
    if captures {
        assert!(
            tags[0].1 > 0,
            "capture control must have retained lexical inputs"
        );
    }
    assert!(
        tags[0].0,
        "E106-F01: an ordinary returned callable must exit Iterate through Inl"
    );
}

#[test]
fn nested_returned_callable_exits_iterate() {
    require_exit("A", false);
}

#[test]
fn callable_return_after_real_tail_transfer_exits_iterate() {
    require_exit("B", false);
}

#[test]
fn captured_callable_using_its_argument_exits_iterate() {
    require_exit("CAPTURED", true);
}

#[test]
fn legacy_unselected_root_callable_return_exits_iterate() {
    require_exit("TOP", false);
}

#[test]
fn genuine_callable_tail_transfer_stays_inr() {
    for name in ["A", "B"] {
        let graph = cat(name);
        let transfers = graph.nodes.values().filter(|node| {
            let CatNode::Compose { outer, inner } = node else { return false; };
            let Some(CatNode::Curry { func, .. }) = graph.get_node(*inner) else { return false; };
            matches!(graph.get_node(*outer), Some(CatNode::Inr))
                && matches!(graph.get_node(*func), Some(CatNode::Constant(value)) if value == "0")
        }).count();
        assert_eq!(
            transfers, 1,
            "the saturated self-call still transfers its callable state"
        );
    }
}

#[test]
fn let_bound_and_nonrecursive_returns_keep_existing_shape() {
    let via_let = cat("LET");
    assert_eq!(iterate_count(&via_let), 1);
    assert!(returned_branch_tags(&via_let).is_empty());
    let ordinary = cat("NONRECURSIVE");
    assert_eq!(iterate_count(&ordinary), 0);
    assert!(returned_branch_tags(&ordinary).is_empty());
}

#[test]
fn scalar_and_variable_tail_results_keep_existing_transfers() {
    for name in ["SCALAR", "VARIABLE"] {
        let graph = cat(name);
        assert_eq!(iterate_count(&graph), 1);
        assert!(returned_branch_tags(&graph).is_empty());
        assert!(graph.nodes.values().any(|n| matches!(n, CatNode::Inl)));
        assert!(graph.nodes.values().any(|n| matches!(n, CatNode::Inr)));
    }
}

#[test]
fn selected_unary_source_root_keeps_stronger_tail_guard() {
    let context = SourceCompilationIdentityContextV1::new(
        vec!["ReturnedCallableRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let carrier = Linker::new()
        .link_p0_s1_bound_with_source_identity(path("TOP").to_str().unwrap(), context)
        .unwrap();
    let tco = tail_graph(carrier.bound());
    let root = *tco.roots.iter().find(|id| matches!(
        tco.get_node(**id), Some(BoundNode::Lambda { name: Some(name), .. }) if name == "loop"
    )).unwrap();
    assert!(tco.source_root_authorities.contains_key(&root));
    assert!(matches!(
        tco.get_node(root),
        Some(BoundNode::Lambda {
            is_tail_recursive: true,
            ..
        })
    ));
    assert!(!tco_detector::has_only_saturated_tail_self_calls(
        &tco, root
    ));
    assert_eq!(iterate_count(&elaborate(&tco).unwrap()), 0);
}

#[test]
fn preservation_and_public_first_boundaries() {
    for name in [
        "A",
        "B",
        "CAPTURED",
        "TOP",
        "LET",
        "VARIABLE",
        "SCALAR",
        "NONRECURSIVE",
    ] {
        let graph = cat(name);
        let nodes: Vec<_> = graph
            .nodes
            .iter()
            .map(|(id, node)| json!([id.as_u32(), format!("{node:?}")]))
            .collect();
        println!(
            "E106_CAT {}",
            json!({"claim":"SOURCE", "case":name, "nodes":nodes,
            "iterates":iterate_count(&graph), "return_branch_tags":returned_branch_tags(&graph)})
        );
        let public = match Linker::new().link_unclassified(path(name).to_str().unwrap()) {
            Err(error) => {
                json!({"stage":"link_unclassified", "status":"ERR", "error":format!("{error:#}")})
            }
            Ok(linked) => {
                let definitions = linked.module().definitions.len();
                let effect = match Linker::new().link_effect_audited(path(name).to_str().unwrap()) {
                    Ok(_) => "OK".to_string(),
                    Err(error) => format!("ERR {error:#}"),
                };
                let session = CompilationSession::host_default();
                let lir = match CompilerPipeline::new(&session).lower_to_lir(linked) {
                    Err(error) => error.to_string(),
                    Ok(_) => panic!("canonical usage-linearity hold unexpectedly cleared"),
                };
                json!({"stage":"link_unclassified", "status":"OK", "definitions":definitions,
                    "effect":effect, "canonical_first_error":lir})
            }
        };
        println!(
            "E106_PUBLIC {}",
            json!({"claim":"SOURCE", "case":name, "observation":public})
        );
    }
}
