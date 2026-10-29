use crate::pcg::arena::{SourceAnchor, SurfaceGraph};
use crate::pcg::ids::SurfaceId;
use crate::pcg::surface_node::SurfaceNode;
use crate::pcg::types::{DelimiterPair, Intrinsic};
use anyhow::{Result, anyhow};
use cranelift_entity::EntityRef;
use std::collections::{HashMap, HashSet};

struct MatchTransform {
    nodes: HashMap<SurfaceId, SurfaceId>,
    // These are source spellings before binding, not post-bound authority.
    // Scan the whole module: a numeral must not be captured even by a binder
    // outside the particular match being transformed.
    binders: HashSet<String>,
    hygiene_known: bool,
}

impl MatchTransform {
    fn new(graph: &SurfaceGraph) -> Self {
        let mut binders = HashSet::new();
        let mut hygiene_known = true;
        let mut add = |id| {
            if let Some(SurfaceNode::Atom(name)) = graph.get_node(id) {
                if is_literal(name) && name.parse::<i64>().is_ok() {
                    binders.insert(name.clone());
                }
                true
            } else if let Some(SurfaceNode::IntegerLiteral(literal)) = graph.get_node(id) {
                // Numeric name slots remain outside the guarded rewrite.
                if let Ok(value) = literal.checked_value() {
                    binders.insert(value.to_string());
                }
                false
            } else {
                // A match in a name/parameter slot can itself lower to an
                // Atom. Keep the predecessor for uncertain binding syntax.
                false
            }
        };
        for node in graph.nodes.values() {
            if let SurfaceNode::Structure { head, .. } = node {
                hygiene_known &= matches!(
                    graph.get_node(*head),
                    Some(SurfaceNode::Atom(_) | SurfaceNode::HIR(_))
                );
            }
            match node {
                SurfaceNode::Structure { head, body, .. } if body.len() == 3 => {
                    match graph.get_node(*head) {
                        Some(SurfaceNode::Atom(name)) if name == "fn" => {
                            // Both predeclared roots and nested self names.
                            hygiene_known &= add(body[0]);
                            if let Some(SurfaceNode::Structure {
                                head, body: params, ..
                            }) = graph.get_node(body[1])
                            {
                                hygiene_known &= !matches!(graph.get_node(*head),
                                    Some(SurfaceNode::Atom(name)) if name == "match");
                                for &param in params {
                                    hygiene_known &= add(param);
                                }
                            } else {
                                hygiene_known = false;
                            }
                        }
                        Some(SurfaceNode::Atom(name)) if name == "let" => {
                            hygiene_known &= add(body[0]);
                        }
                        _ => {}
                    }
                }
                SurfaceNode::Let { pattern, .. } => {
                    hygiene_known &= add(*pattern);
                }
                _ => {}
            }
        }
        Self {
            nodes: HashMap::new(),
            binders,
            hygiene_known,
        }
    }
}

// Only scalar intrinsic expressions are eligible. In a successfully typed
// guard these read I64/Bool values; they cannot consume a closure needed by F.
// Reject shared/cyclic guard graphs conservatively rather than guessing at
// their source occurrence or duplicating a separate primitive whitelist.
fn scalar_guard(graph: &SurfaceGraph, root: SurfaceId) -> bool {
    let mut pending = vec![root];
    let mut seen = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            return false;
        }
        match graph.get_node(id) {
            Some(SurfaceNode::Atom(_) | SurfaceNode::IntegerLiteral(_)) => {}
            Some(SurfaceNode::Structure {
                head,
                body,
                type_params,
                ..
            }) if type_params.is_empty() => {
                let Some(SurfaceNode::Atom(name)) = graph.get_node(*head) else {
                    return false;
                };
                if !seen.insert(*head) {
                    return false;
                }
                let Some(intrinsic) = crate::pcg::phases::binding::resolve_intrinsic(name) else {
                    return false;
                };
                if !matches!(
                    crate::compiler::categorical_elaboration::intrinsic_node(&intrinsic),
                    Ok(crate::pcg::cat_node::CatNode::ResolvedPrimitive { .. })
                ) {
                    return false;
                }
                pending.extend(body.iter().copied());
            }
            _ => return false,
        }
    }
    true
}

fn literal_case(graph: &SurfaceGraph, id: SurfaceId) -> bool {
    matches!(graph.get_node(id), Some(SurfaceNode::Structure { body, .. })
        if body.first().is_some_and(|pattern|
    graph.get_node(*pattern).is_some_and(|node| match node {
        SurfaceNode::IntegerLiteral(_) => true,
        SurfaceNode::Atom(name) => is_literal(name),
        _ => false,
    })))
}

pub fn desugar_match(graph: &SurfaceGraph) -> Result<SurfaceGraph> {
    // Reginald's Optimization: lower bound * 2 to accommodate cascade expansion
    let mut new_graph = SurfaceGraph::new_with_capacity(graph.nodes.len() * 2);
    let mut node_map = MatchTransform::new(graph);
    new_graph.source_identity_context = graph.source_identity_context.clone();

    for &root in &graph.roots {
        let new_root = transform_recursive(graph, &mut new_graph, &mut node_map, root)?;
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

// Continuations preserve the recursive walk's depth-first child order and
// postorder node allocation. Match cases resume right-to-left, body then guard.
enum TransformWork {
    Enter(SurfaceId),
    Clone {
        id: SurfaceId,
        node: SurfaceNode,
        anchor: SourceAnchor,
    },
    Match {
        id: SurfaceId,
        next: usize,
        scrutinee: SurfaceId,
        current_else: Option<SurfaceId>,
        following_literal: bool,
        anchor: SourceAnchor,
    },
    Case {
        id: SurfaceId,
        next: usize,
        scrutinee: SurfaceId,
        case_id: SurfaceId,
        pattern: SurfaceId,
        body: SurfaceId,
        guard: Option<SurfaceId>,
        body_ids: smallvec::SmallVec<[SurfaceId; 4]>,
        current_else: Option<SurfaceId>,
        following_literal: bool,
        anchor: SourceAnchor,
    },
}

// Retain the private entry name used by the existing guarded-match fixtures;
// the implementation below has no recursive calls.
fn transform_recursive(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut MatchTransform,
    root: SurfaceId,
) -> Result<SurfaceId> {
    let mut pending = vec![TransformWork::Enter(root)];
    while let Some(work) = pending.pop() {
        match work {
            TransformWork::Enter(id) => {
                if mapping.nodes.contains_key(&id) {
                    continue;
                }
                let node = &old.nodes[id];
                let anchor = old.provenance[id].clone();
                if let SurfaceNode::Structure { head, body, .. } = node {
                    if matches!(&old.nodes[*head], SurfaceNode::Atom(name) if name == "match") {
                        if body.len() < 2 {
                            return Err(anyhow!("Match expression must have at least one case"));
                        }
                        pending.push(TransformWork::Match {
                            id,
                            next: body.len() - 1,
                            scrutinee: body[0],
                            current_else: None,
                            following_literal: false,
                            anchor: SourceAnchor::Derived {
                                old_id: id.index() as u32,
                                rule: "match_desugar",
                            },
                        });
                        pending.push(TransformWork::Enter(body[0]));
                        continue;
                    }
                }
                let mut node = node.clone();
                let mut children = Vec::new();
                // This existing exhaustive remapper lists precisely the edges
                // clone_node visited, in the same order. Keep their old IDs until
                // the children finish; the second remap installs their results.
                node.try_remap_children::<std::convert::Infallible>(|child| {
                    children.push(child);
                    Ok(child)
                })
                .unwrap();
                pending.push(TransformWork::Clone { id, node, anchor });
                pending.extend(children.into_iter().rev().map(TransformWork::Enter));
            }
            TransformWork::Clone {
                id,
                mut node,
                anchor,
            } => {
                node.try_remap_children::<std::convert::Infallible>(|child| {
                    Ok(mapping.nodes[&child])
                })
                .unwrap();
                let new_id = new.add_node(node, anchor);
                mapping.nodes.insert(id, new_id);
            }
            TransformWork::Match {
                id,
                next,
                scrutinee,
                current_else,
                following_literal,
                anchor,
            } => {
                if next == 0 {
                    mapping.nodes.insert(id, current_else.unwrap());
                    continue;
                }
                let SurfaceNode::Structure { body, .. } = &old.nodes[id] else {
                    unreachable!("match continuation belongs to a Structure");
                };
                let case_id = body[next];
                let body_ids = match &old.nodes[case_id] {
                    SurfaceNode::Structure { body, .. } => body.clone(),
                    _ => return Err(anyhow!("Expected case to be a Structure")),
                };
                if body_ids.len() < 2 {
                    return Err(anyhow!("Case must have a pattern and a body"));
                }
                let pattern = body_ids[0];
                let (guard, body) = if body_ids.len() == 3 {
                    (Some(body_ids[1]), body_ids[2])
                } else {
                    (None, body_ids[1])
                };
                pending.push(TransformWork::Case {
                    id,
                    next,
                    scrutinee,
                    case_id,
                    pattern,
                    body,
                    guard,
                    body_ids,
                    current_else,
                    following_literal,
                    anchor,
                });
                if let Some(guard) = guard {
                    pending.push(TransformWork::Enter(guard));
                }
                pending.push(TransformWork::Enter(body));
            }
            TransformWork::Case {
                id,
                next,
                scrutinee,
                case_id,
                pattern,
                body,
                guard,
                body_ids,
                current_else,
                following_literal,
                anchor,
            } => {
                let scrutinee_new = mapping.nodes[&scrutinee];
                let body_new = mapping.nodes[&body];
                let guard_new = guard.map(|guard| (guard, mapping.nodes[&guard]));
                let result = generate_case_expression(
                    old,
                    new,
                    mapping,
                    scrutinee_new,
                    pattern,
                    body_new,
                    guard_new,
                    current_else,
                    following_literal,
                    anchor.clone(),
                );
                // Keep the predecessor's cloned case inventory live through
                // body/guard traversal and case construction, then retire it.
                drop(body_ids);
                let current_else = Some(result?);
                pending.push(TransformWork::Match {
                    id,
                    next: next - 1,
                    scrutinee,
                    current_else,
                    following_literal: literal_case(old, case_id),
                    anchor,
                });
            }
        }
    }
    Ok(mapping.nodes[&root])
}

#[allow(clippy::too_many_arguments)]
fn generate_case_expression(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut MatchTransform,
    scrutinee: SurfaceId,
    pattern_id: SurfaceId,
    mut current_body: SurfaceId,
    guard: Option<(SurfaceId, SurfaceId)>,
    else_expr: Option<SurfaceId>,
    following_literal: bool,
    anchor: SourceAnchor,
) -> Result<SurfaceId> {
    if let Some((guard, guard_new)) = guard {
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

fn integer_pattern_key(node: &SurfaceNode) -> Option<String> {
    match node {
        SurfaceNode::IntegerLiteral(literal) => {
            literal.checked_value().ok().map(|value| value.to_string())
        }
        SurfaceNode::Atom(name) if is_literal(name) && name.parse::<i64>().is_ok() => {
            Some(name.clone())
        }
        _ => None,
    }
}

fn is_literal(s: &str) -> bool {
    s.starts_with("\0STR:") || s.chars().all(|c| c.is_ascii_digit() || c == '-')
}

fn add_atom(new: &mut SurfaceGraph, name: &str, anchor: SourceAnchor) -> SurfaceId {
    new.add_node(SurfaceNode::Atom(name.to_string()), anchor)
}

fn generate_structure(
    new: &mut SurfaceGraph,
    head_name: &str,
    body: Vec<SurfaceId>,
    anchor: SourceAnchor,
) -> SurfaceId {
    let head_id = add_atom(new, head_name, anchor.clone());
    new.add_node(
        SurfaceNode::Structure {
            head: head_id,
            delim: DelimiterPair::Brace,
            body: body.into(),
            type_params: smallvec::smallvec![],
        },
        anchor,
    )
}

fn generate_intrinsic_structure(
    new: &mut SurfaceGraph,
    intrinsic: Intrinsic,
    body: Vec<SurfaceId>,
    anchor: SourceAnchor,
) -> SurfaceId {
    let head_id = new.add_node(SurfaceNode::HIR(intrinsic), anchor.clone());
    new.add_node(
        SurfaceNode::Structure {
            head: head_id,
            delim: DelimiterPair::Brace,
            body: body.into(),
            type_params: smallvec::smallvec![],
        },
        anchor,
    )
}

#[cfg(test)]
#[path = "hir_transform/guarded_match_population_tests.rs"]
mod guarded_match_population_tests;

#[cfg(test)]
#[path = "hir_transform/guarded_match_tests.rs"]
mod guarded_match_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn atom(graph: &mut SurfaceGraph, value: &str) -> SurfaceId {
        graph.add_node(SurfaceNode::Atom(value.into()), SourceAnchor::Synthetic)
    }

    fn structure(
        graph: &mut SurfaceGraph,
        head: SurfaceId,
        body: impl IntoIterator<Item = SurfaceId>,
    ) -> SurfaceId {
        graph.add_node(
            SurfaceNode::Structure {
                head,
                delim: DelimiterPair::Brace,
                body: body.into_iter().collect(),
                type_params: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        )
    }

    #[test]
    fn literal_match_uses_resolved_equality_intrinsic() {
        let mut graph = SurfaceGraph::new();
        let match_head = atom(&mut graph, "match");
        let case_head = atom(&mut graph, "case");
        let scrutinee = atom(&mut graph, "value");
        let literal = atom(&mut graph, "1");
        let ten = atom(&mut graph, "10");
        let literal_case = structure(&mut graph, case_head, [literal, ten]);
        let fallback_head = atom(&mut graph, "case");
        let wildcard = atom(&mut graph, "_");
        let twenty = atom(&mut graph, "20");
        let fallback = structure(&mut graph, fallback_head, [wildcard, twenty]);
        let root = structure(&mut graph, match_head, [scrutinee, literal_case, fallback]);
        graph.mark_as_root(root);

        let transformed = desugar_match(&graph).expect("literal match should desugar");
        assert!(
            transformed
                .nodes
                .values()
                .any(|node| matches!(node, SurfaceNode::HIR(Intrinsic::Eq)))
        );
        assert!(!transformed.nodes.values().any(|node| {
            matches!(node, SurfaceNode::Atom(name) if name == "=" || name == "==")
        }));
    }

    #[test]
    fn constructor_match_is_rejected_explicitly() {
        let mut graph = SurfaceGraph::new();
        let match_head = atom(&mut graph, "match");
        let case_head = atom(&mut graph, "case");
        let scrutinee = atom(&mut graph, "value");
        let constructor_head = atom(&mut graph, "Some");
        let binding = atom(&mut graph, "x");
        let constructor = structure(&mut graph, constructor_head, [binding]);
        let body = atom(&mut graph, "1");
        let case = structure(&mut graph, case_head, [constructor, body]);
        let root = structure(&mut graph, match_head, [scrutinee, case]);
        graph.mark_as_root(root);

        let error = desugar_match(&graph)
            .err()
            .expect("constructor patterns must not become fictional calls");
        assert!(error.to_string().contains("Constructor pattern 'Some'"));
    }
}

#[cfg(test)]
#[path = "hir_transform/cp008_stack_tests.rs"]
mod cp008_stack_tests;
