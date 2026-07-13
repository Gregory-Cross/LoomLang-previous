use crate::pcg::arena::BoundGraph;
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::BoundId;
use crate::pcg::types::EscapeAnalysis;
use anyhow::Result;

pub struct FlowAnalysis {}

impl FlowAnalysis {
    pub fn analyze(graph: &BoundGraph) -> Result<BoundGraph> {
        let mut new_graph = graph.clone(); // Pure functional clone

        // Flow Analysis only needs to mutate the metadata on Lambda nodes
        // (escape_info). It does not need to add/remove nodes or alter edges.
        let mut updates: Vec<(BoundId, EscapeAnalysis)> = Vec::new();

        for (id, node) in new_graph.nodes.iter() {
            if let BoundNode::Lambda { .. } = node {
                let escape = Self::analyze_lambda_escape(&new_graph, id);
                updates.push((id, escape));
            }
        }

        for (id, escape) in updates {
            if let BoundNode::Lambda { escape_info, .. } = &mut new_graph.nodes[id] {
                *escape_info = escape;
            }
        }

        Ok(new_graph)
    }

    fn analyze_lambda_escape(graph: &BoundGraph, lambda_id: BoundId) -> EscapeAnalysis {
        // For Phase 5, implement conservative escape analysis:
        // If a lambda has captures and its usage is anything other than direct invocation,
        // we mark it FullEscape. If it has no captures, it doesn't matter as much,
        // but we'll mark it FullEscape just to be safe if it's passed around.

        let node = match graph.get_node(lambda_id) {
            Some(BoundNode::Lambda { name, .. }) => name.clone(),
            _ => return EscapeAnalysis::FullEscape,
        };

        if let Some(_name) = node {
            // Tracing all usages without a def-use chain is expensive.
            // For now, conservatively return FullEscape.
            EscapeAnalysis::FullEscape
        } else {
            // Anonymous lambda.
            EscapeAnalysis::FullEscape
        }
    }
}
