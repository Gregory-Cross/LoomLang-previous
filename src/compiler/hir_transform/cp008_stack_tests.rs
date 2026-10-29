use super::*;
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::surface_node::{IntegerLiteral, IntegerRadix};
use crate::pcg::types::PatternKind;
use std::{io::Write, process::Command};

const LEVELS: usize = 100_000;
const STACK_BYTES: usize = 512 * 1024;

fn parse(source: &str) -> SurfaceGraph {
    Parser::new(Lexer::lex(source).unwrap())
        .parse_to_pcg_instance()
        .unwrap()
}

fn structure(graph: &mut SurfaceGraph, head: SurfaceId, body: &[SurfaceId]) -> SurfaceId {
    graph.add_node(
        SurfaceNode::Structure {
            head,
            delim: DelimiterPair::Brace,
            body: body.iter().copied().collect(),
            type_params: smallvec::smallvec![],
        },
        SourceAnchor::Synthetic,
    )
}

fn atom(graph: &mut SurfaceGraph, name: &str) -> SurfaceId {
    graph.add_node(SurfaceNode::Atom(name.into()), SourceAnchor::Synthetic)
}

fn compare_graphs(subject: &SurfaceGraph, parent: &SurfaceGraph) {
    assert_eq!(subject.roots, parent.roots);
    assert_eq!(subject.nodes.len(), parent.nodes.len());
    for ((left_id, left), (right_id, right)) in subject.nodes.iter().zip(parent.nodes.iter()) {
        assert_eq!(left_id, right_id);
        assert_eq!(left, right, "node order/value at {left_id:?}");
        assert_eq!(subject.provenance[left_id], parent.provenance[right_id]);
    }
    assert_eq!(subject.source_root_origins, parent.source_root_origins);
}

fn compare(graph: &SurfaceGraph) {
    match (parent_desugar_match(graph), desugar_match(graph)) {
        (Ok(parent), Ok(subject)) => compare_graphs(&subject, &parent),
        (Err(parent), Err(subject)) => assert_eq!(subject.to_string(), parent.to_string()),
        _ => panic!("parent and subject disagree on success/error"),
    }
    // Private-entry callers can observe a partially constructed arena on Err.
    // Compare that allocation/memo prefix too, before stopping at the first error.
    let mut subject = SurfaceGraph::new();
    let mut parent = SurfaceGraph::new();
    let mut subject_map = MatchTransform::new(graph);
    let mut parent_map = MatchTransform::new(graph);
    for &root in &graph.roots {
        let left = transform_recursive(graph, &mut subject, &mut subject_map, root);
        let right = parent_transform_recursive(graph, &mut parent, &mut parent_map, root);
        assert_eq!(
            left.as_ref().map(|id| *id).map_err(ToString::to_string),
            right.as_ref().map(|id| *id).map_err(ToString::to_string)
        );
        compare_graphs(&subject, &parent);
        assert_eq!(subject_map.nodes, parent_map.nodes);
        match (left, right) {
            (Ok(left), Ok(right)) => {
                subject.mark_as_root(left);
                parent.mark_as_root(right);
            }
            (Err(_), Err(_)) => break,
            _ => unreachable!(),
        }
    }
}

fn deep() {
    let mut graph = SurfaceGraph::new();
    let wrap = atom(&mut graph, "wrap");
    let match_head = atom(&mut graph, "match");
    let case_head = atom(&mut graph, "case");
    let wildcard = atom(&mut graph, "_");
    let scrutinee = atom(&mut graph, "scrutinee");
    let mut root = atom(&mut graph, "leaf");
    for level in 0..LEVELS {
        root = if level % 2 == 0 {
            let case = structure(&mut graph, case_head, &[wildcard, root]);
            structure(&mut graph, match_head, &[scrutinee, case])
        } else {
            structure(&mut graph, wrap, &[root])
        };
    }
    graph.mark_as_root(root);
    let transformed = desugar_match(&graph).unwrap();
    assert_eq!(transformed.nodes.len(), LEVELS / 2 + 3);
    let mut id = transformed.roots[0];
    for _ in 0..LEVELS / 2 {
        let SurfaceNode::Structure { head, body, .. } = &transformed.nodes[id] else {
            panic!("expected every surviving wrapper");
        };
        assert_eq!(transformed.nodes[*head], SurfaceNode::Atom("wrap".into()));
        assert_eq!(body.len(), 1);
        id = body[0];
    }
    assert_eq!(transformed.nodes[id], SurfaceNode::Atom("leaf".into()));
}

#[test]
fn cp008_hir_deep_small_stack() {
    if std::env::var("LOOM_CP008_STAGE1_CHILD").as_deref() == Ok("hir") {
        #[cfg(windows)]
        unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                #[link_name = "SetErrorMode"]
                fn set_error_mode(mode: u32) -> u32;
            }
            set_error_mode(0x0001 | 0x0002 | 0x8000);
        }
        println!("CP008-HIR-CHILD-START");
        std::io::stdout().flush().unwrap();
        std::thread::Builder::new()
            .name("cp008-hir-512k".into())
            .stack_size(STACK_BYTES)
            .spawn(deep)
            .unwrap()
            .join()
            .unwrap();
        println!("CP008-HIR-100000-512K-OK");
        return;
    }
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "compiler::hir_transform::cp008_stack_tests::cp008_hir_deep_small_stack",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("LOOM_CP008_STAGE1_CHILD", "hir");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("CP008-HIR-100000-512K-OK"),
        "isolated child status={}\nstdout={stdout}\nstderr={stderr}",
        output.status
    );
}

#[test]
fn cp008_hir_matches_parent_fixtures_and_errors() {
    for source in [
        include_str!("../../../tests/fixtures/lir/recursive_factorial.loom"),
        include_str!("../../../tests/fixtures/lir/iterate_factorial.loom"),
        include_str!("../../../tests/fixtures/lir/captured_tail_recursion.loom"),
        "fn{f, {x}, match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{_, 0}}}",
        "fn{f, {x}, match{x, case{1, add{x, 1}, 10}, case{z, z}}}",
        "fn{unrelated, {1}, 1}\nfn{f, {x}, match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{_, 0}}}",
        "fn{f, {x}, let{match{x, case{_, 1}}, 5, match{x, case{1, eq{x, 5}, 10}, case{2, 20}, case{_, 0}}}}",
        "match{0}",
        "match{0, not_a_case}",
        "match{0, case{_}}",
        "match{0, case{1, 10}}",
        "match{0, case{_, true, 10}}",
        "match{0, case{Some{x}, 10}, case{_, 0}}",
        "match{0, case{1}, not_a_case}",
        "match{0, case{_, 10, match{0}, match{0}}}",
        "match{0, arbitrary_case_head{_, 10}}",
        "match{0, case{_, match{0, not_a_case}, match{0}}, case{_, 0}}",
    ] {
        compare(&parse(source));
    }
    for guard in ["eq{x, 1}", "x", "probe{x}", "eq{\"a\", \"a\"}"] {
        for next in ["2", "z", "_", "0x2"] {
            compare(&parse(&format!(
                "fn{{f, {{x}}, match{{x, case{{1, {guard}, 10}}, case{{{next}, 20}}, case{{_, 0}}}}}}"
            )));
        }
    }
}

#[test]
fn cp008_hir_preserves_every_edge_kind_sharing_and_root_order() {
    let mut graph = SurfaceGraph::new();
    let a = atom(&mut graph, "a");
    let b = atom(&mut graph, "b");
    let c = atom(&mut graph, "c");
    let nodes = [
        SurfaceNode::IntegerLiteral(IntegerLiteral {
            digits: "2a".into(),
            radix: IntegerRadix::Hexadecimal,
        }),
        SurfaceNode::HIR(Intrinsic::Eq),
        SurfaceNode::Structure {
            head: a,
            delim: DelimiterPair::Brace,
            body: smallvec::smallvec![b, c, b],
            type_params: smallvec::smallvec!["T".into()],
        },
        SurfaceNode::Lambda { param: b, body: a },
        SurfaceNode::Let {
            pattern: c,
            value: a,
        },
        SurfaceNode::If {
            condition: c,
            then_branch: a,
            else_branch: Some(b),
        },
        SurfaceNode::If {
            condition: c,
            then_branch: b,
            else_branch: None,
        },
        SurfaceNode::Case {
            scrutinee: b,
            branches: smallvec::smallvec![c, a, c],
        },
        SurfaceNode::Pattern {
            kind: PatternKind::Variable("p".into()),
            bindings: smallvec::smallvec![c, b],
        },
        SurfaceNode::Module {
            name: "m".into(),
            declarations: smallvec::smallvec![b, a],
        },
        SurfaceNode::Constructor {
            name: "C".into(),
            fields: smallvec::smallvec![c, a],
        },
        SurfaceNode::Drop {
            value: c,
            cascade: Some(a),
        },
        SurfaceNode::Drop {
            value: b,
            cascade: None,
        },
        SurfaceNode::RcInc {
            value: a,
            cascade: Some(c),
        },
        SurfaceNode::RcInc {
            value: c,
            cascade: None,
        },
        SurfaceNode::Metadata {
            target: b,
            key: "k".into(),
            value: "v".into(),
        },
        SurfaceNode::Error,
        SurfaceNode::Import {
            module_path: vec!["module".into()],
        },
    ];
    for node in nodes {
        let old_id = graph.nodes.len() as u32;
        let id = graph.add_node(
            node,
            SourceAnchor::Derived {
                old_id,
                rule: "cp008_fixture",
            },
        );
        graph.mark_as_root(id);
    }
    let duplicate = graph.roots[2];
    graph.mark_as_root(duplicate);
    compare(&graph);
    // A shared completed match must reuse its memoized ID across parents/roots.
    let mut graph = parse("match{1, case{1, 10}, case{_, 20}}");
    let shared = graph.roots[0];
    let head = atom(&mut graph, "wrap");
    let root = structure(&mut graph, head, &[shared, shared]);
    graph.mark_as_root(root);
    graph.mark_as_root(shared);
    compare(&graph);
}

// Parent recursive oracle copied from exact 0c2b1f3 preimage; test-only.
fn parent_desugar_match(graph: &SurfaceGraph) -> Result<SurfaceGraph> {
    // Reginald's Optimization: lower bound * 2 to accommodate cascade expansion
    let mut new_graph = SurfaceGraph::new_with_capacity(graph.nodes.len() * 2);
    let mut node_map = MatchTransform::new(graph);
    new_graph.source_identity_context = graph.source_identity_context.clone();

    for &root in &graph.roots {
        let new_root = parent_transform_recursive(graph, &mut new_graph, &mut node_map, root)?;
        new_graph.mark_as_root(new_root);
        if let Some(origin) = graph.source_root_origins.get(&root) {
            new_graph
                .source_root_origins
                .insert(new_root, origin.clone());
        } else if graph.source_identity_context.is_some()
            && !matches!(graph.get_node(root), Some(SurfaceNode::Import { .. }))
        {
            return Err(anyhow!(
                "I2A source root {root:?} lost declaration authority during HIR transformation"
            ));
        }
    }

    Ok(new_graph)
}

fn parent_transform_recursive(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut MatchTransform,
    id: SurfaceId,
) -> Result<SurfaceId> {
    if let Some(&new_id) = mapping.nodes.get(&id) {
        return Ok(new_id);
    }

    let node = &old.nodes[id];
    let anchor = old.provenance[id].clone();

    let new_id = match node {
        SurfaceNode::Structure { head, body, .. } => {
            if let SurfaceNode::Atom(name) = &old.nodes[*head] {
                if name == "match" {
                    let synthetic_anchor = SourceAnchor::Derived {
                        old_id: id.index() as u32,
                        rule: "match_desugar",
                    };

                    if body.len() < 2 {
                        return Err(anyhow!("Match expression must have at least one case"));
                    }

                    let scrutinee_id = parent_transform_recursive(old, new, mapping, body[0])?;
                    let mut current_else: Option<SurfaceId> = None;

                    let mut following_literal = false;
                    for &case_id in body[1..].iter().rev() {
                        current_else = Some(parent_generate_case_expression(
                            old,
                            new,
                            mapping,
                            scrutinee_id,
                            case_id,
                            current_else,
                            following_literal,
                            synthetic_anchor.clone(),
                        )?);
                        following_literal = literal_case(old, case_id);
                    }

                    current_else.unwrap()
                } else {
                    parent_clone_node(old, new, mapping, node, anchor)?
                }
            } else {
                parent_clone_node(old, new, mapping, node, anchor)?
            }
        }
        _ => parent_clone_node(old, new, mapping, node, anchor)?,
    };

    mapping.nodes.insert(id, new_id);
    Ok(new_id)
}

fn parent_clone_node(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut MatchTransform,
    node: &SurfaceNode,
    anchor: SourceAnchor,
) -> Result<SurfaceId> {
    let mut new_node = node.clone();

    // Remap all inner IDs
    match &mut new_node {
        SurfaceNode::Structure { head, body, .. } => {
            *head = parent_transform_recursive(old, new, mapping, *head)?;
            for child in body.iter_mut() {
                *child = parent_transform_recursive(old, new, mapping, *child)?;
            }
        }
        SurfaceNode::Lambda { param, body } => {
            *param = parent_transform_recursive(old, new, mapping, *param)?;
            *body = parent_transform_recursive(old, new, mapping, *body)?;
        }
        SurfaceNode::Let { pattern, value } => {
            *pattern = parent_transform_recursive(old, new, mapping, *pattern)?;
            *value = parent_transform_recursive(old, new, mapping, *value)?;
        }
        SurfaceNode::If {
            condition,
            then_branch,
            else_branch,
        } => {
            *condition = parent_transform_recursive(old, new, mapping, *condition)?;
            *then_branch = parent_transform_recursive(old, new, mapping, *then_branch)?;
            if let Some(e) = else_branch {
                *e = parent_transform_recursive(old, new, mapping, *e)?;
            }
        }
        SurfaceNode::Case {
            scrutinee,
            branches,
        } => {
            *scrutinee = parent_transform_recursive(old, new, mapping, *scrutinee)?;
            for branch in branches.iter_mut() {
                *branch = parent_transform_recursive(old, new, mapping, *branch)?;
            }
        }
        SurfaceNode::Pattern { bindings, .. } => {
            for b in bindings.iter_mut() {
                *b = parent_transform_recursive(old, new, mapping, *b)?;
            }
        }
        SurfaceNode::Module { declarations, .. } => {
            for d in declarations.iter_mut() {
                *d = parent_transform_recursive(old, new, mapping, *d)?;
            }
        }
        SurfaceNode::Constructor { fields, .. } => {
            for f in fields.iter_mut() {
                *f = parent_transform_recursive(old, new, mapping, *f)?;
            }
        }
        SurfaceNode::Drop { value, cascade } => {
            *value = parent_transform_recursive(old, new, mapping, *value)?;
            if let Some(c) = cascade {
                *c = parent_transform_recursive(old, new, mapping, *c)?;
            }
        }
        SurfaceNode::RcInc { value, cascade } => {
            *value = parent_transform_recursive(old, new, mapping, *value)?;
            if let Some(c) = cascade {
                *c = parent_transform_recursive(old, new, mapping, *c)?;
            }
        }
        SurfaceNode::Metadata { target, .. } => {
            *target = parent_transform_recursive(old, new, mapping, *target)?;
        }
        _ => {}
    }

    Ok(new.add_node(new_node, anchor))
}

#[allow(clippy::too_many_arguments)]
fn parent_generate_case_expression(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut MatchTransform,
    scrutinee: SurfaceId,
    case_struct_id: SurfaceId,
    else_expr: Option<SurfaceId>,
    following_literal: bool,
    anchor: SourceAnchor,
) -> Result<SurfaceId> {
    let body_ids = match &old.nodes[case_struct_id] {
        SurfaceNode::Structure { body, .. } => body.clone(),
        _ => return Err(anyhow!("Expected case to be a Structure")),
    };

    if body_ids.len() < 2 {
        return Err(anyhow!("Case must have a pattern and a body"));
    }

    let pattern_id = body_ids[0];
    let (guard_id, body_id) = if body_ids.len() == 3 {
        (Some(body_ids[1]), body_ids[2])
    } else {
        (None, body_ids[1])
    };

    let mut current_body = parent_transform_recursive(old, new, mapping, body_id)?;

    if let Some(guard) = guard_id {
        let guard_new = parent_transform_recursive(old, new, mapping, guard)?;
        let else_id = else_expr
            .ok_or_else(|| anyhow!("Guarded match must have a following fallback case"))?;
        if let Some(pattern) = integer_pattern_key(&old.nodes[pattern_id]) {
            if following_literal
                && mapping.hygiene_known
                && !mapping.binders.contains(&pattern)
                && scalar_guard(old, guard)
            {
                // Decide first, then dispatch once. F remains unevaluated on
                // success and g remains unevaluated on a pattern mismatch.
                // Do not allocate the old, now-unreachable inner conditional.
                let literal = new.add_node(old.nodes[pattern_id].clone(), anchor.clone());
                let test = generate_intrinsic_structure(
                    new,
                    Intrinsic::Eq,
                    vec![scrutinee, literal],
                    anchor.clone(),
                );
                let left = new.add_node(old.nodes[pattern_id].clone(), anchor.clone());
                let right = new.add_node(old.nodes[pattern_id].clone(), anchor.clone());
                let never = generate_intrinsic_structure(
                    new,
                    Intrinsic::Neq,
                    vec![left, right],
                    anchor.clone(),
                );
                let decision =
                    generate_structure(new, "if", vec![test, guard_new, never], anchor.clone());
                return Ok(generate_structure(
                    new,
                    "if",
                    vec![decision, current_body, else_id],
                    anchor,
                ));
            }
        }
        current_body = generate_structure(
            new,
            "if",
            vec![guard_new, current_body, else_id],
            anchor.clone(),
        );
    }

    match &old.nodes[pattern_id] {
        SurfaceNode::Structure { head, body: _, .. } => {
            let ctor_name = if let SurfaceNode::Atom(name) = &old.nodes[*head] {
                name.clone()
            } else {
                return Err(anyhow!("Constructor pattern head must be an Atom"));
            };
            Err(anyhow!(
                "Constructor pattern '{}' is not supported until categorical case lowering is available",
                ctor_name
            ))
        }
        SurfaceNode::IntegerLiteral(literal) => {
            let val_node =
                new.add_node(SurfaceNode::IntegerLiteral(literal.clone()), anchor.clone());
            let eq_check = generate_intrinsic_structure(
                new,
                Intrinsic::Eq,
                vec![scrutinee, val_node],
                anchor.clone(),
            );
            let else_node = else_expr
                .ok_or_else(|| anyhow!("Non-exhaustive literal match requires a fallback case"))?;
            Ok(generate_structure(
                new,
                "if",
                vec![eq_check, current_body, else_node],
                anchor,
            ))
        }
        SurfaceNode::Atom(name) => {
            if name == "_" {
                Ok(current_body)
            } else if is_literal(&name) {
                let val_node = add_atom(new, &name, anchor.clone());
                let eq_check = generate_intrinsic_structure(
                    new,
                    Intrinsic::Eq,
                    vec![scrutinee, val_node],
                    anchor.clone(),
                );
                let else_node = else_expr.ok_or_else(|| {
                    anyhow!("Non-exhaustive literal match requires a fallback case")
                })?;
                Ok(generate_structure(
                    new,
                    "if",
                    vec![eq_check, current_body, else_node],
                    anchor.clone(),
                ))
            } else {
                let var_node = add_atom(new, &name, anchor.clone());
                Ok(generate_structure(
                    new,
                    "let",
                    vec![var_node, scrutinee, current_body],
                    anchor.clone(),
                ))
            }
        }
        _ => Err(anyhow!("Unsupported pattern type in desugaring")),
    }
}
