// src/pcg/phases/tco_detector.rs
// Phase 4: Tail Call Optimization Detection (Pure Functional on BoundGraph)
//
// Analyzes BoundGraph to identify tail-recursive functions.
// Returns a new BoundGraph with `is_tail_recursive` set on qualifying Lambda nodes.

use crate::pcg::arena::BoundGraph;
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::BoundId;
use anyhow::Result;
use std::collections::HashSet;

/// Detect tail-recursive functions in the BoundGraph (pure functional pass)
pub fn detect_tail_calls(graph: &BoundGraph) -> Result<BoundGraph> {
    let mut new_graph = graph.clone();

    // Collect all named Lambda node IDs
    let lambda_ids: Vec<BoundId> = new_graph
        .nodes
        .iter()
        .filter_map(|(id, node)| {
            if let BoundNode::Lambda { name: Some(_), .. } = node {
                Some(id)
            } else {
                None
            }
        })
        .collect();

    let mut tail_recursive_ids: Vec<BoundId> = Vec::new();

    for lambda_id in lambda_ids {
        if let Some(BoundNode::Lambda { body, .. }) = new_graph.get_node(lambda_id) {
            let body = *body;

            // Find all self-recursive calls directly using Binder targets
            let recursive_calls = find_self_calls(&new_graph, lambda_id, body);

            if recursive_calls.is_empty() {
                continue;
            }

            // Check if ALL recursive calls are in tail position
            let all_tail = recursive_calls
                .iter()
                .all(|&call_id| find_tail_path(&new_graph, body, call_id));

            if all_tail {
                tail_recursive_ids.push(lambda_id);
            }
        }
    }

    // Apply the mutations to the cloned graph
    for lambda_id in tail_recursive_ids {
        if let Some(BoundNode::Lambda {
            is_tail_recursive, ..
        }) = new_graph.get_node_mut(lambda_id)
        {
            *is_tail_recursive = true;
        }
    }

    Ok(new_graph)
}

/// Find all self-calls within a function body.
///
/// A self-call is a `Structure` whose head is a `Variable` pointing directly
/// to the current Lambda node. Thanks to the lexical Binder, any shadowing of the
/// function's name would cause the target ID to point to a different local binder,
/// making the check a simple O(1) comparison.
fn find_self_calls(graph: &BoundGraph, current_lambda: BoundId, body: BoundId) -> Vec<BoundId> {
    let mut calls = Vec::new();
    let mut visited = HashSet::new();
    let mut stack = vec![body];

    while let Some(node_id) = stack.pop() {
        if !visited.insert(node_id) {
            continue;
        }

        if let Some(node) = graph.get_node(node_id) {
            match node {
                BoundNode::Structure {
                    head,
                    body: struct_body,
                    ..
                } => {
                    // Check if head resolves directly to current_lambda
                    if let Some(BoundNode::Variable(target_id)) = graph.get_node(*head) {
                        if *target_id == current_lambda {
                            calls.push(node_id);
                        }
                    }
                    // Recurse into children
                    stack.push(*head);
                    for &child in struct_body {
                        stack.push(child);
                    }
                }
                BoundNode::Lambda {
                    body: lambda_body, ..
                } => {
                    // Don't recurse into nested lambdas — they have their own TCO analysis
                    let _ = lambda_body;
                }
                BoundNode::Let {
                    pattern,
                    value,
                    body: let_body,
                } => {
                    stack.push(*pattern);
                    stack.push(*value);
                    stack.push(*let_body);
                }
                BoundNode::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    stack.push(*condition);
                    stack.push(*then_branch);
                    stack.push(*else_branch);
                }
                BoundNode::Constructor { fields, .. } => {
                    for &field in fields {
                        stack.push(field);
                    }
                }
                _ => {}
            }
        }
    }

    calls
}

/// Recursively check if there exists a tail path from `current` to `target`.
fn find_tail_path(graph: &BoundGraph, current: BoundId, target: BoundId) -> bool {
    if current == target {
        return true;
    }

    if let Some(node) = graph.get_node(current) {
        match node {
            // If-else: both branches are in tail position
            BoundNode::If {
                then_branch,
                else_branch,
                ..
            } => {
                find_tail_path(graph, *then_branch, target)
                    || find_tail_path(graph, *else_branch, target)
            }
            // Let: only the body is in tail position (value is NOT)
            BoundNode::Let { body, .. } => find_tail_path(graph, *body, target),
            _ => false,
        }
    } else {
        false
    }
}
