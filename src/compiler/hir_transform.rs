use crate::pcg::arena::{SourceAnchor, SurfaceGraph};
use crate::pcg::ids::SurfaceId;
use crate::pcg::surface_node::SurfaceNode;
use crate::pcg::types::{DelimiterPair, Intrinsic};
use anyhow::{Result, anyhow};
use cranelift_entity::EntityRef;
use std::collections::HashMap;

pub fn desugar_match(graph: &SurfaceGraph) -> Result<SurfaceGraph> {
    // Reginald's Optimization: lower bound * 2 to accommodate cascade expansion
    let mut new_graph = SurfaceGraph::new_with_capacity(graph.nodes.len() * 2);
    let mut node_map = HashMap::new();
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

fn transform_recursive(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut HashMap<SurfaceId, SurfaceId>,
    id: SurfaceId,
) -> Result<SurfaceId> {
    if let Some(&new_id) = mapping.get(&id) {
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

                    let scrutinee_id = transform_recursive(old, new, mapping, body[0])?;
                    let mut current_else: Option<SurfaceId> = None;

                    for &case_id in body[1..].iter().rev() {
                        current_else = Some(generate_case_expression(
                            old,
                            new,
                            mapping,
                            scrutinee_id,
                            case_id,
                            current_else,
                            synthetic_anchor.clone(),
                        )?);
                    }

                    current_else.unwrap()
                } else {
                    clone_node(old, new, mapping, node, anchor)?
                }
            } else {
                clone_node(old, new, mapping, node, anchor)?
            }
        }
        _ => clone_node(old, new, mapping, node, anchor)?,
    };

    mapping.insert(id, new_id);
    Ok(new_id)
}

fn clone_node(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut HashMap<SurfaceId, SurfaceId>,
    node: &SurfaceNode,
    anchor: SourceAnchor,
) -> Result<SurfaceId> {
    let mut new_node = node.clone();

    // Remap all inner IDs
    match &mut new_node {
        SurfaceNode::Structure { head, body, .. } => {
            *head = transform_recursive(old, new, mapping, *head)?;
            for child in body.iter_mut() {
                *child = transform_recursive(old, new, mapping, *child)?;
            }
        }
        SurfaceNode::Lambda { param, body } => {
            *param = transform_recursive(old, new, mapping, *param)?;
            *body = transform_recursive(old, new, mapping, *body)?;
        }
        SurfaceNode::Let { pattern, value } => {
            *pattern = transform_recursive(old, new, mapping, *pattern)?;
            *value = transform_recursive(old, new, mapping, *value)?;
        }
        SurfaceNode::If {
            condition,
            then_branch,
            else_branch,
        } => {
            *condition = transform_recursive(old, new, mapping, *condition)?;
            *then_branch = transform_recursive(old, new, mapping, *then_branch)?;
            if let Some(e) = else_branch {
                *e = transform_recursive(old, new, mapping, *e)?;
            }
        }
        SurfaceNode::Case {
            scrutinee,
            branches,
        } => {
            *scrutinee = transform_recursive(old, new, mapping, *scrutinee)?;
            for branch in branches.iter_mut() {
                *branch = transform_recursive(old, new, mapping, *branch)?;
            }
        }
        SurfaceNode::Pattern { bindings, .. } => {
            for b in bindings.iter_mut() {
                *b = transform_recursive(old, new, mapping, *b)?;
            }
        }
        SurfaceNode::Module { declarations, .. } => {
            for d in declarations.iter_mut() {
                *d = transform_recursive(old, new, mapping, *d)?;
            }
        }
        SurfaceNode::Constructor { fields, .. } => {
            for f in fields.iter_mut() {
                *f = transform_recursive(old, new, mapping, *f)?;
            }
        }
        SurfaceNode::Drop { value, cascade } => {
            *value = transform_recursive(old, new, mapping, *value)?;
            if let Some(c) = cascade {
                *c = transform_recursive(old, new, mapping, *c)?;
            }
        }
        SurfaceNode::RcInc { value, cascade } => {
            *value = transform_recursive(old, new, mapping, *value)?;
            if let Some(c) = cascade {
                *c = transform_recursive(old, new, mapping, *c)?;
            }
        }
        SurfaceNode::Metadata { target, .. } => {
            *target = transform_recursive(old, new, mapping, *target)?;
        }
        _ => {}
    }

    Ok(new.add_node(new_node, anchor))
}

fn generate_case_expression(
    old: &SurfaceGraph,
    new: &mut SurfaceGraph,
    mapping: &mut HashMap<SurfaceId, SurfaceId>,
    scrutinee: SurfaceId,
    case_struct_id: SurfaceId,
    else_expr: Option<SurfaceId>,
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

    let mut current_body = transform_recursive(old, new, mapping, body_id)?;

    if let Some(guard) = guard_id {
        let guard_new = transform_recursive(old, new, mapping, guard)?;
        let else_id = else_expr
            .ok_or_else(|| anyhow!("Guarded match must have a following fallback case"))?;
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
