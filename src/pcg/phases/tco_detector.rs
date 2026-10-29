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

            // A tail transfer must supply the complete declared source state.
            let all_tail = recursive_calls.iter().all(|&call_id| {
                self_call_is_saturated(&new_graph, lambda_id, call_id)
                    && find_tail_path(&new_graph, body, call_id)
            });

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

/// Saturation is established from the bound declaration and original Structure
/// operands, never from a packed argument or a generated helper's signature.
pub(crate) fn self_call_is_saturated(
    graph: &BoundGraph,
    current_lambda: BoundId,
    call: BoundId,
) -> bool {
    let Some(BoundNode::Lambda { params, .. }) = graph.get_node(current_lambda) else {
        return false;
    };
    let Some(BoundNode::Structure { head, body, .. }) = graph.get_node(call) else {
        return false;
    };
    body.len() == params.len()
        && matches!(graph.get_node(*head), Some(BoundNode::Variable(target)) if *target == current_lambda)
}

/// Recheck the selected unary Iterate boundary even when a supplied graph has
/// an already-set optimization flag. Apply has no selected textual authority.
pub(crate) fn has_only_saturated_tail_self_calls(
    graph: &BoundGraph,
    current_lambda: BoundId,
) -> bool {
    let Some(BoundNode::Lambda {
        params,
        body,
        captures,
        ..
    }) = graph.get_node(current_lambda)
    else {
        return false;
    };
    // This helper authorizes only the selected unary optimization. Saturation
    // never comes from the eventual helper ABI or from a packed product value.
    if params.len() != 1 {
        return false;
    }
    let declared_arity = params.len();

    enum Work {
        Enter { node: BoundId, tail: bool },
        Leave { node: BoundId, tail: bool },
    }

    let mut pending = Vec::new();
    pending.push(Work::Enter {
        node: *body,
        tail: true,
    });
    // Parameter nodes are structural binders. Capture metadata instead names
    // binding targets, including the declaration itself for a textual self
    // reference; it is not an edge into another declaration's body.
    for &parameter in params {
        pending.push(Work::Enter {
            node: parameter,
            tail: false,
        });
    }
    if captures
        .iter()
        .any(|&capture| graph.get_node(capture).is_none())
    {
        return false;
    }

    let mut active = std::collections::HashSet::<BoundId>::new();
    let mut complete = std::collections::HashSet::<(BoundId, bool)>::new();
    let mut saw_saturated_tail_self_call = false;

    while let Some(work) = pending.pop() {
        let (node_id, tail) = match work {
            Work::Leave { node, tail } => {
                active.remove(&node);
                complete.insert((node, tail));
                continue;
            }
            Work::Enter { node, tail } => (node, tail),
        };

        // Check the active path before memoization: a completed occurrence in
        // another context must not conceal a later structural cycle.
        if node_id == current_lambda || active.contains(&node_id) {
            return false;
        }
        // Tail and non-tail occurrences of a shared node are distinct proof
        // obligations. Node-only visitation would miss a non-tail reuse.
        if complete.contains(&(node_id, tail)) {
            continue;
        }
        let Some(node) = graph.get_node(node_id) else {
            return false;
        };
        if tail
            && !matches!(
                node,
                BoundNode::If { .. }
                    | BoundNode::Structure { .. }
                    | BoundNode::Variable(_)
                    | BoundNode::Literal(_)
                    | BoundNode::Constructor { .. }
                    | BoundNode::HIR(_)
            )
        {
            // A tail Let crosses a generated helper boundary. Its ordinary
            // curried route preserves source semantics without a loop proof.
            return false;
        }
        active.insert(node_id);
        pending.push(Work::Leave {
            node: node_id,
            tail,
        });

        // Exhaustive structural child inventory. There is deliberately no
        // catch-all: any new BoundNode variant needs an explicit disposition.
        match node {
            BoundNode::Variable(target) => {
                // Permitted head references are consumed by Structure below.
                // Any self Variable arriving here is a value/alias/unsupported
                // use, even if another occurrence of it was a valid call head.
                if *target == current_lambda {
                    return false;
                }
            }
            BoundNode::Binder(_) | BoundNode::HIR(_) | BoundNode::Literal(_) => {}
            BoundNode::Structure { head, body, .. } => {
                let direct_self_head = matches!(
                    graph.get_node(*head),
                    Some(BoundNode::Variable(target)) if *target == current_lambda
                );
                if direct_self_head {
                    if !tail || body.len() != declared_arity {
                        return false;
                    }
                    // This exact head edge is the sole permitted self use.
                    // It is inspected here, not globally marked as visited.
                    saw_saturated_tail_self_call = true;
                } else {
                    pending.push(Work::Enter {
                        node: *head,
                        tail: false,
                    });
                }
                for &argument in body {
                    pending.push(Work::Enter {
                        node: argument,
                        tail: false,
                    });
                }
            }
            BoundNode::Lambda {
                params,
                body,
                captures,
                ..
            } => {
                // A nested lambda is a different invocation boundary. Its
                // references to the outer declaration must disable this loop.
                // Check captured binding targets without traversing their bodies.
                pending.push(Work::Enter {
                    node: *body,
                    tail: false,
                });
                for &parameter in params {
                    pending.push(Work::Enter {
                        node: parameter,
                        tail: false,
                    });
                }
                if captures
                    .iter()
                    .any(|&capture| capture == current_lambda || graph.get_node(capture).is_none())
                {
                    return false;
                }
            }
            BoundNode::Let {
                pattern,
                value,
                body,
            } => {
                pending.push(Work::Enter {
                    node: *pattern,
                    tail: false,
                });
                pending.push(Work::Enter {
                    node: *value,
                    tail: false,
                });
                pending.push(Work::Enter { node: *body, tail });
            }
            BoundNode::If {
                condition,
                then_branch,
                else_branch,
            } => {
                pending.push(Work::Enter {
                    node: *condition,
                    tail: false,
                });
                pending.push(Work::Enter {
                    node: *then_branch,
                    tail,
                });
                pending.push(Work::Enter {
                    node: *else_branch,
                    tail,
                });
            }
            BoundNode::Apply { func, args } => {
                // The selected textual route establishes Structure operands;
                // Apply cannot provide the required self-call head authority.
                pending.push(Work::Enter {
                    node: *func,
                    tail: false,
                });
                pending.push(Work::Enter {
                    node: *args,
                    tail: false,
                });
            }
            BoundNode::Constructor { fields, .. } => {
                for &field in fields {
                    pending.push(Work::Enter {
                        node: field,
                        tail: false,
                    });
                }
            }
            BoundNode::Metadata { target, .. } => {
                pending.push(Work::Enter {
                    node: *target,
                    tail: false,
                });
            }
            BoundNode::Drop { value, cascade } | BoundNode::RcInc { value, cascade } => {
                pending.push(Work::Enter {
                    node: *value,
                    tail: false,
                });
                if let Some(cascade) = cascade {
                    pending.push(Work::Enter {
                        node: *cascade,
                        tail: false,
                    });
                }
            }
        }
    }

    saw_saturated_tail_self_call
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

/// Check tail paths depth-first, preserving then-before-else short-circuit order.
fn find_tail_path(graph: &BoundGraph, current: BoundId, target: BoundId) -> bool {
    let mut pending = vec![current];
    while let Some(current) = pending.pop() {
        if current == target {
            return true;
        }
        match graph.get_node(current) {
            Some(BoundNode::If {
                then_branch,
                else_branch,
                ..
            }) => {
                // LIFO: the complete then subtree precedes the else subtree.
                pending.push(*else_branch);
                pending.push(*then_branch);
            }
            Some(BoundNode::Let { body, .. }) => pending.push(*body),
            _ => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "tco_detector/cp008_stack_tests.rs"]
mod cp008_stack_tests;
