use super::*;
use crate::compiler::hir_transform::desugar_match;
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::{arena::SourceAnchor, phases::binding::BindingResolver};
use cranelift_entity::EntityRef;
use std::{io::Write, process::Command};

const LEVELS: usize = 100_000;
const STACK_BYTES: usize = 512 * 1024;

fn add(graph: &mut BoundGraph, node: BoundNode) -> BoundId {
    graph.add_node(node, SourceAnchor::Synthetic)
}

fn deep() {
    let mut graph = BoundGraph::new();
    let target = add(&mut graph, BoundNode::Literal("target".into()));
    let other = add(&mut graph, BoundNode::Literal("other".into()));
    let mut root = target;
    for level in 0..LEVELS {
        root = if level % 2 == 0 {
            add(
                &mut graph,
                BoundNode::If {
                    condition: other,
                    then_branch: root,
                    else_branch: other,
                },
            )
        } else {
            add(
                &mut graph,
                BoundNode::Let {
                    pattern: other,
                    value: other,
                    body: root,
                },
            )
        };
    }
    assert!(find_tail_path(&graph, root, target));
    let absent = BoundId::new(graph.nodes.len() + 1);
    assert!(!find_tail_path(&graph, root, absent));
}

#[test]
fn cp008_tco_deep_small_stack() {
    if std::env::var("LOOM_CP008_STAGE1_CHILD").as_deref() == Ok("tco") {
        #[cfg(windows)]
        unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                #[link_name = "SetErrorMode"]
                fn set_error_mode(mode: u32) -> u32;
            }
            set_error_mode(0x0001 | 0x0002 | 0x8000);
        }
        println!("CP008-TCO-CHILD-START");
        std::io::stdout().flush().unwrap();
        std::thread::Builder::new()
            .name("cp008-tco-512k".into())
            .stack_size(STACK_BYTES)
            .spawn(deep)
            .unwrap()
            .join()
            .unwrap();
        println!("CP008-TCO-100000-512K-OK");
        return;
    }
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "pcg::phases::tco_detector::cp008_stack_tests::cp008_tco_deep_small_stack",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("LOOM_CP008_STAGE1_CHILD", "tco");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("CP008-TCO-100000-512K-OK"),
        "isolated child status={}\nstdout={stdout}\nstderr={stderr}",
        output.status
    );
}

#[test]
fn cp008_tco_matches_parent_fixtures_and_flags() {
    for source in [
        include_str!("../../../../tests/fixtures/lir/recursive_factorial.loom"),
        include_str!("../../../../tests/fixtures/lir/iterate_factorial.loom"),
        include_str!("../../../../tests/fixtures/lir/captured_tail_recursion.loom"),
        "fn{f, {x}, if{eq{x, 0}, 0, f{sub{x, 1}}}}",
        "fn{f, {x}, let{y, f{sub{x, 1}}, y}}",
        "fn{f, {x}, if{eq{x, 0}, f{x}, let{y, 0, f{y}}}}",
    ] {
        let graph = Parser::new(Lexer::lex(source).unwrap())
            .parse_to_pcg_instance()
            .unwrap();
        let graph = desugar_match(&graph).unwrap();
        let graph = BindingResolver::resolve(&graph).unwrap();
        let mut ids: Vec<_> = graph.nodes.keys().collect();
        ids.push(BoundId::new(graph.nodes.len() + 3));
        for &current in &ids {
            for &target in &ids {
                assert_eq!(
                    find_tail_path(&graph, current, target),
                    parent_find_tail_path(&graph, current, target),
                    "{current:?} -> {target:?}"
                );
            }
        }
        let subject = detect_tail_calls(&graph).unwrap();
        let parent = parent_detect_tail_calls(&graph).unwrap();
        assert_eq!(subject.roots, parent.roots);
        assert_eq!(subject.nodes.len(), parent.nodes.len());
        for ((left_id, left), (right_id, right)) in subject.nodes.iter().zip(parent.nodes.iter()) {
            assert_eq!(left_id, right_id);
            assert_eq!(left, right);
            assert_eq!(subject.provenance[left_id], parent.provenance[right_id]);
        }
    }
}

#[test]
fn cp008_tco_preserves_short_circuit_and_ignored_edges() {
    let mut graph = BoundGraph::new();
    let target = add(&mut graph, BoundNode::Literal("target".into()));
    let other = add(&mut graph, BoundNode::Literal("other".into()));
    let cycle = add(
        &mut graph,
        BoundNode::Let {
            pattern: target,
            value: target,
            body: other,
        },
    );
    if let BoundNode::Let { body, .. } = graph.get_node_mut(cycle).unwrap() {
        *body = cycle;
    }
    let root = add(
        &mut graph,
        BoundNode::If {
            condition: cycle,
            then_branch: target,
            else_branch: cycle,
        },
    );
    assert!(parent_find_tail_path(&graph, root, target));
    assert!(find_tail_path(&graph, root, target));
    let ignored = add(
        &mut graph,
        BoundNode::Let {
            pattern: target,
            value: target,
            body: other,
        },
    );
    assert!(!find_tail_path(&graph, ignored, target));
    assert_eq!(
        find_tail_path(&graph, ignored, target),
        parent_find_tail_path(&graph, ignored, target)
    );
    let invalid = BoundId::new(graph.nodes.len() + 7);
    assert!(find_tail_path(&graph, invalid, invalid));
    assert!(!find_tail_path(&graph, invalid, target));
}

// Parent recursive oracle copied from exact 0c2b1f3 preimage; test-only.
fn parent_detect_tail_calls(graph: &BoundGraph) -> Result<BoundGraph> {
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
                    && parent_find_tail_path(&new_graph, body, call_id)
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

fn parent_find_tail_path(graph: &BoundGraph, current: BoundId, target: BoundId) -> bool {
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
                parent_find_tail_path(graph, *then_branch, target)
                    || parent_find_tail_path(graph, *else_branch, target)
            }
            // Let: only the body is in tail position (value is NOT)
            BoundNode::Let { body, .. } => parent_find_tail_path(graph, *body, target),
            _ => false,
        }
    } else {
        false
    }
}
