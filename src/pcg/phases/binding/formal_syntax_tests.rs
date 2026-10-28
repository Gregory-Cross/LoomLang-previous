//! Binding refuses unsupported formals without changing supported binder identity.
use super::BindingResolver;
use crate::compiler::hir_transform::desugar_match;
use crate::compiler::linker::Linker;
use crate::parser::lexer::Lexer;
use crate::parser::parser::Parser;
use crate::pcg::arena::BoundGraph;
use crate::pcg::bound_node::BoundNode;
use std::path::PathBuf;

const CONTAINER_ERROR: &str = "function parameters must be a structure";
const FORMAL_ERROR: &str = "unsupported formal parameter: expected an atom";
const A: &str = include_str!("fixtures/unsupported_container.loom");
const B: &str = include_str!("fixtures/unsupported_formal.loom");
const C: &str = include_str!("fixtures/mixed_formals.loom");

fn bind(source: &str, instance: bool) -> anyhow::Result<BoundGraph> {
    let tokens = Lexer::lex(source).expect("regression source must lex");
    let parsed = if instance {
        Parser::new_with_file(tokens, PathBuf::from("formal-syntax.loom")).parse_to_pcg_instance()
    } else {
        Parser::parse_to_pcg(tokens)
    }
    .expect("regression source must parse");
    let lowered = desugar_match(&parsed).expect("regression source must lower to HIR");
    BindingResolver::resolve(&lowered)
}

fn refuses(source: &str, expected: &str) {
    for instance in [false, true] {
        let error = bind(source, instance)
            .err()
            .expect("E103-F01: unsupported formals must refuse, not publish a smaller Lambda");
        assert_eq!(error.to_string(), expected);
    }
}

fn linker_refuses(fixture: &str, expected: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/pcg/phases/binding/fixtures")
        .join(fixture);
    let error = Linker::new()
        .link_unclassified(path.to_str().unwrap())
        .err()
        .expect("E103-F01: public linking must refuse, not publish reduced parameter counts");
    assert_eq!(error.to_string(), expected);
}

#[test]
fn nonstructure_formal_container_refuses() {
    refuses(A, CONTAINER_ERROR);
}

#[test]
fn structured_formal_refuses() {
    refuses(B, FORMAL_ERROR);
}

#[test]
fn mixed_formals_refuse_without_shrinking_arity() {
    refuses(C, FORMAL_ERROR);
}

#[test]
fn public_linker_refuses_nonstructure_container() {
    linker_refuses("unsupported_container.loom", CONTAINER_ERROR);
}

#[test]
fn public_linker_refuses_structured_formal() {
    linker_refuses("unsupported_formal.loom", FORMAL_ERROR);
}

#[test]
fn public_linker_refuses_mixed_formals() {
    linker_refuses("mixed_formals.loom", FORMAL_ERROR);
}

#[test]
fn wildcard_neighbor_and_hex_container_refuse() {
    refuses("fn{f,{_,add{1,2},x},x}", FORMAL_ERROR);
    refuses("fn{main,0x2A,42}", CONTAINER_ERROR);
}

fn supported() -> [(&'static str, &'static [&'static str], Option<usize>); 8] {
    [
        ("fn{main,{},42}", &[], None),
        ("fn{f,{x},x}", &["x"], Some(0)),
        ("fn{f,{x,y},y}", &["x", "y"], Some(1)),
        ("fn{f,{_},42}", &["_"], None),
        ("fn{f,{1},1}", &["1"], Some(0)),
        ("fn{f,{x,x},x}", &["x", "x"], Some(1)),
        ("fn{f,params{x},x}", &["x"], Some(0)),
        ("fn{f,[x],x}", &["x"], Some(0)),
    ]
}

#[test]
fn supported_atom_formals_preserve_binder_identity() {
    for (source, names, variable) in supported() {
        for instance in [false, true] {
            let graph = bind(source, instance).unwrap();
            assert_eq!(graph.roots.len(), 1);
            let Some(BoundNode::Lambda { params, body, .. }) = graph.get_node(graph.roots[0])
            else {
                panic!("expected one Lambda");
            };
            assert_eq!(params.len(), names.len(), "{source}");
            for (id, name) in params.iter().zip(names) {
                assert_eq!(
                    graph.get_node(*id),
                    Some(&BoundNode::Binder((*name).into()))
                );
            }
            let expected_body = variable.map_or_else(
                || BoundNode::Literal("42".into()),
                |index| BoundNode::Variable(params[index]),
            );
            assert_eq!(graph.get_node(*body), Some(&expected_body), "{source}");
        }
    }
}

#[test]
fn hexadecimal_formal_keeps_existing_refusal() {
    refuses("fn{f,{0x2A},42}", "integer literal cannot name a parameter");
}

#[test]
fn bounded_preservation_census() {
    // Observation only. The refusal and preservation tests above own correctness.
    let changing = [
        ("A", A),
        ("B", B),
        ("C", C),
        ("D", "fn{f,{_,add{1,2},x},x}"),
        ("E", "fn{main,0x2A,42}"),
    ];
    for (id, source) in changing.into_iter().chain(
        supported()
            .into_iter()
            .map(|(source, _, _)| ("supported", source)),
    ) {
        let observation = match bind(source, false) {
            Ok(graph) => {
                let parameters: Vec<_> = graph
                    .roots
                    .iter()
                    .map(|root| {
                        let Some(BoundNode::Lambda { name, params, .. }) = graph.get_node(*root)
                        else {
                            panic!("expected Lambda in census");
                        };
                        serde_json::json!({"name": name, "arity": params.len()})
                    })
                    .collect();
                serde_json::json!({"claim": "SOURCE", "id": id, "source": source,
                    "status": "ACCEPTED_AT_BINDING", "parameters": parameters})
            }
            Err(error) => serde_json::json!({"claim": "SOURCE", "id": id, "source": source,
                "status": "REFUSED_AT_BINDING", "error": error.to_string()}),
        };
        println!("E103_CENSUS {observation}");
    }
}
