//! Owning parser/binding regressions. This file also compiles on the unfixed
//! base through REGRESSIONS-ONLY.patch: it uses no new integer-node API.
use super::{ParseError, Parser};
use crate::compiler::hir_transform::desugar_match;
use crate::parser::lexer::{Lexer, Token};
use crate::pcg::arena::{BoundGraph, SourceAnchor, SurfaceGraph};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::{BoundId, SurfaceId};
use crate::pcg::phases::binding::BindingResolver;
use crate::pcg::surface_node::SurfaceNode;
use std::path::PathBuf;

const FILE: &str = "parser-literal-field-regression.loom";

fn parse(source: &str, instance: bool) -> Result<SurfaceGraph, Vec<ParseError>> {
    let tokens = Lexer::lex(source).unwrap();
    if instance {
        Parser::new_with_file(tokens, PathBuf::from(FILE)).parse_to_pcg_instance()
    } else {
        Parser::parse_to_pcg(tokens)
    }
}

fn bound_body(source: &str, instance: bool) -> (BoundGraph, BoundId) {
    let parsed = parse(source, instance).unwrap();
    let lowered = desugar_match(&parsed).unwrap();
    let bound = BindingResolver::resolve(&lowered).unwrap();
    assert_eq!(bound.roots.len(), 1);
    let body = match bound.get_node(bound.roots[0]) {
        Some(BoundNode::Lambda { body, .. }) => *body,
        other => panic!("expected one bound function, got {other:?}"),
    };
    (bound, body)
}

fn assert_literal(source: &str, expected: &str, instance: bool) {
    let (bound, body) = bound_body(source, instance);
    assert_eq!(
        bound.get_node(body),
        Some(&BoundNode::Literal(expected.into()))
    );
}

fn hexadecimal_equivalence(instance: bool) {
    for (hex, decimal) in [("0x10", "16"), ("0xFF", "255"), ("0x1_0", "16")] {
        for spelling in [hex, decimal] {
            let source = format!("fn{{main,{{}},{spelling}}}");
            let graph = parse(&source, instance).unwrap();
            let body = structure(&graph, graph.roots[0], "fn")[2];
            let span = graph.get_span(body).unwrap();
            assert_eq!(span.start.offset, source.find(spelling).unwrap());
            assert_eq!(span.end.offset, span.start.offset + spelling.len());
            assert_eq!(span.file, instance.then(|| PathBuf::from(FILE)));
            let (bound, body) = bound_body(&source, instance);
            assert_eq!(
                bound.get_node(body),
                Some(&BoundNode::Literal(decimal.into()))
            );
            assert_eq!(bound.provenance[body], SourceAnchor::Exact(span));
        }
    }
}

fn hexadecimal_no_capture(instance: bool) {
    for (name, literal, value) in [("A", "0xA", "10"), ("FF", "0xFF", "255")] {
        assert_literal(&format!("fn{{main,{{{name}}},{literal}}}"), value, instance);
    }
}

fn hexadecimal_range(instance: bool) {
    for spelling in ["9223372036854775807", "0x7fff_ffff_ffff_ffff"] {
        assert_literal(
            &format!("fn{{main,{{}},{spelling}}}"),
            "9223372036854775807",
            instance,
        );
    }
    for spelling in [
        "0x8000_0000_0000_0000",
        "0xffff_ffff_ffff_ffff",
        "0x10000000000000000",
    ] {
        let source = format!("fn{{main,{{}},{spelling}}}");
        let graph = parse(&source, instance).unwrap();
        let lowered = desugar_match(&graph).unwrap();
        let error = BindingResolver::resolve(&lowered)
            .err()
            .expect("hexadecimal overflow must refuse");
        assert!(error.to_string().contains("integer literal"));
    }
}

fn structure(graph: &SurfaceGraph, id: SurfaceId, expected: &str) -> Vec<SurfaceId> {
    let Some(SurfaceNode::Structure { head, body, .. }) = graph.get_node(id) else {
        panic!("expected {expected} structure")
    };
    assert!(matches!(graph.get_node(*head), Some(SurfaceNode::Atom(name)) if name == expected));
    body.to_vec()
}

fn atom(graph: &SurfaceGraph, id: SurfaceId, expected: &str) {
    assert!(matches!(graph.get_node(id), Some(SurfaceNode::Atom(name)) if name == expected));
}

fn field(graph: &SurfaceGraph, id: SurfaceId, name: &str) -> SurfaceId {
    let body = structure(graph, id, "field");
    assert_eq!(body.len(), 2);
    atom(graph, body[0], name);
    body[1]
}

fn first_field(instance: bool) {
    let source = "box{x: Int}";
    let graph = parse(source, instance).unwrap();
    assert_eq!(graph.roots.len(), 1);
    let body = structure(&graph, graph.roots[0], "box");
    assert_eq!(body.len(), 1);
    atom(&graph, field(&graph, body[0], "x"), "Int");
    let span = graph.get_span(body[0]).unwrap();
    assert_eq!(span.start.offset, 4);
    assert_eq!(span.end.offset, 10);
    assert_eq!(span.file, instance.then(|| PathBuf::from(FILE)));
}

fn nested_fields(instance: bool) {
    let graph = parse("box{plain, x: Int, y: List{Pair{Int, Bool}}}", instance).unwrap();
    let body = structure(&graph, graph.roots[0], "box");
    assert_eq!(body.len(), 3);
    atom(&graph, body[0], "plain");
    atom(&graph, field(&graph, body[1], "x"), "Int");
    let list = structure(&graph, field(&graph, body[2], "y"), "List");
    assert_eq!(list.len(), 1);
    let pair = structure(&graph, list[0], "Pair");
    assert_eq!(pair.len(), 2);
    atom(&graph, pair[0], "Int");
    atom(&graph, pair[1], "Bool");

    let graph = parse("box{x: Box{inner: Int}}", instance).unwrap();
    let outer = structure(&graph, graph.roots[0], "box");
    let nested = structure(&graph, field(&graph, outer[0], "x"), "Box");
    assert_eq!(nested.len(), 1);
    atom(&graph, field(&graph, nested[0], "inner"), "Int");
}

#[test]
fn hexadecimal_numeric_equivalence_static_parser() {
    hexadecimal_equivalence(false);
}

#[test]
fn hexadecimal_numeric_equivalence_instance_parser() {
    hexadecimal_equivalence(true);
}

#[test]
fn hexadecimal_literals_do_not_capture_parameters_static_parser() {
    hexadecimal_no_capture(false);
}

#[test]
fn hexadecimal_literals_do_not_capture_parameters_instance_parser() {
    hexadecimal_no_capture(true);
}

#[test]
fn hexadecimal_range_refusal_static_parser() {
    hexadecimal_range(false);
}

#[test]
fn hexadecimal_range_refusal_instance_parser() {
    hexadecimal_range(true);
}

#[test]
fn colon_first_field_static_parser() {
    first_field(false);
}

#[test]
fn colon_first_field_instance_parser() {
    first_field(true);
}

#[test]
fn colon_nested_and_multiple_fields_static_parser() {
    nested_fields(false);
}

#[test]
fn colon_nested_and_multiple_fields_instance_parser() {
    nested_fields(true);
}

#[test]
fn ordinary_names_decimal_and_structure_controls() {
    for instance in [false, true] {
        assert_literal("fn{main,{},42}", "42", instance);
        let (bound, body) = bound_body("fn{main,{A},A}", instance);
        let Some(BoundNode::Lambda { params, .. }) = bound.get_node(bound.roots[0]) else {
            panic!("function")
        };
        assert_eq!(params.len(), 1);
        assert_eq!(bound.get_node(body), Some(&BoundNode::Variable(params[0])));
        let graph = parse("box{a, b}", instance).unwrap();
        let body = structure(&graph, graph.roots[0], "box");
        assert_eq!(body.len(), 2);
        atom(&graph, body[0], "a");
        atom(&graph, body[1], "b");
    }
}

#[test]
fn malformed_hexadecimal_lexer_controls() {
    for source in ["0x", "0xG", "0x_1", "0x1_", "0x1__0"] {
        assert!(Lexer::lex(source).is_err(), "{source}");
    }
    let tokens = Lexer::lex("0xA/0x2").unwrap();
    assert!(matches!(&tokens[0], Token::HexRational(n, d, _) if n == "A" && d == "2"));
}

#[test]
fn missing_and_malformed_field_type_controls() {
    for instance in [false, true] {
        for source in ["box{x:}", "box{x:, y: Int}", "box{x: Int)", "box{: Int}"] {
            assert!(
                !parse(source, instance)
                    .err()
                    .expect("malformed field must refuse")
                    .is_empty()
            );
        }
    }
}

#[test]
fn hexadecimal_patterns_remain_literals_through_match_lowering() {
    let source = "fn{main,{A,x},match{x,case{0xA,eq{x,0},2},case{0xB,3},case{_,4}}}";
    for instance in [false, true] {
        let (bound, _) = bound_body(source, instance);
        for value in ["10", "11"] {
            assert!(
                bound
                    .nodes
                    .values()
                    .any(|node| { matches!(node, BoundNode::Literal(actual) if actual == value) })
            );
        }
        assert_eq!(
            bound
                .nodes
                .values()
                .filter(|node| matches!(node, BoundNode::Binder(name) if name == "A"))
                .count(),
            1
        );
        assert!(
            !bound
                .nodes
                .values()
                .any(|node| { matches!(node, BoundNode::Binder(name) if name == "B") })
        );
    }
}

#[test]
fn hexadecimal_literals_are_not_binding_names() {
    for instance in [false, true] {
        for source in [
            "fn{0xA,{},0}",
            "fn{main,{0xA},0}",
            "fn{main,{x},fn{0xA,{},x}}",
            "fn{main,{},let{0xA,1,2}}",
        ] {
            let parsed = parse(source, instance).unwrap();
            let lowered = desugar_match(&parsed).unwrap();
            let error = BindingResolver::resolve(&lowered)
                .err()
                .expect("hexadecimal literal in a name slot must refuse");
            assert!(error.to_string().contains("integer literal"));
        }
    }
}

#[test]
fn decimal_numeric_parameter_binding_is_unchanged() {
    let source = "fn{main,{1},1}";
    for instance in [false, true] {
        let (bound, body) = bound_body(source, instance);
        let Some(BoundNode::Lambda { params, .. }) = bound.get_node(bound.roots[0]) else {
            panic!("function")
        };
        assert_eq!(params.len(), 1);
        assert_eq!(
            bound.get_node(params[0]),
            Some(&BoundNode::Binder("1".into()))
        );
        assert_eq!(bound.get_node(body), Some(&BoundNode::Variable(params[0])));
        let parsed = parse(source, instance).unwrap();
        let parsed_body = structure(&parsed, parsed.roots[0], "fn")[2];
        atom(&parsed, parsed_body, "1");
    }
}

#[test]
fn decimal_leading_zero_spelling_is_unchanged() {
    let source = "fn{main,{},00016}";
    for instance in [false, true] {
        assert_literal(source, "00016", instance);
        let parsed = parse(source, instance).unwrap();
        let body = structure(&parsed, parsed.roots[0], "fn")[2];
        atom(&parsed, body, "00016");
    }
}

#[test]
fn decimal_overflow_binding_stage_is_unchanged() {
    let source = "fn{main,{},9223372036854775808}";
    for instance in [false, true] {
        // Binding retains the text; existing later numeric consumers own range errors.
        assert_literal(source, "9223372036854775808", instance);
        let parsed = parse(source, instance).unwrap();
        let body = structure(&parsed, parsed.roots[0], "fn")[2];
        atom(&parsed, body, "9223372036854775808");
    }
    assert!("9223372036854775808".parse::<i64>().is_err());
}

fn character_refusal(instance: bool) {
    for (source, spelling, value) in [
        ("fn{main,{A},'A'}", "'A'", 'A'),
        ("fn{main,{},'A'}", "'A'", 'A'),
        ("fn{main,{},'+'}", "'+'", '+'),
        ("fn{main,{},'7'}", "'7'", '7'),
        ("fn{main,{},\n'\\n'}", r"'\n'", '\n'),
        (r"fn{main,{A},'\u{41}'}", r"'\u{41}'", 'A'),
    ] {
        let tokens = Lexer::lex(source).unwrap();
        let quoted: Vec<_> = tokens
            .iter()
            .filter_map(|token| match token {
                Token::Char(ch, span) => Some((*ch, *span)),
                _ => None,
            })
            .collect();
        assert_eq!(quoted.len(), 1, "{source}");
        assert_eq!(quoted[0].0, value, "{source}");
        assert_eq!(quoted[0].1.start.offset, source.find(spelling).unwrap());
        assert_eq!(
            quoted[0].1.end.offset,
            quoted[0].1.start.offset + spelling.len()
        );

        let errors = parse(source, instance)
            .err()
            .expect("character literal must refuse before binding");
        let unsupported: Vec<_> = errors
            .iter()
            .filter(|error| error.message == "Character literals are not supported")
            .collect();
        assert_eq!(unsupported.len(), 1, "{source}");
        let mut expected_span = super::lexer_span_to_pcg(quoted[0].1);
        expected_span.file = instance.then(|| PathBuf::from(FILE));
        assert_eq!(unsupported[0].span, expected_span, "{source}");
    }
}

#[test]
fn character_literals_refuse_static_parser() {
    character_refusal(false);
}

#[test]
fn character_literals_refuse_instance_parser() {
    character_refusal(true);
}

#[test]
fn string_literals_remain_literals_in_both_parsers() {
    for instance in [false, true] {
        for (source, value) in [
            (r#"fn{main,{A},"A"}"#, "A"),
            (r#"fn{main,{},"+"}"#, "+"),
            (r#"fn{main,{},"7"}"#, "7"),
            (r#"fn{main,{},"\n"}"#, "\n"),
            (r#"fn{main,{},"'A'"}"#, "'A'"),
        ] {
            let marked = format!("\x00STR:{value}");
            let graph = parse(source, instance).unwrap();
            let body = structure(&graph, graph.roots[0], "fn")[2];
            atom(&graph, body, &marked);
            assert_literal(source, &marked, instance);
        }
    }
}
