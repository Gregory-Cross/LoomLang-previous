//! CP008-F01 stage 9a: closure-planning ownership claims on an explicit stack.
//! The reference below is the parent's recursive `assign_owner` from 8aed369,
//! only renamed, so claims are compared with the parent's own code on the same
//! graphs, prior claims and definition order.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

const SMALL: usize = 512 * 1024;
const LARGE: usize = 64 * 1024 * 1024;

#[test]
fn cp008_s9a_deep_compose_chain_is_claimed_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    let (claimed, nodes) = on_stack(SMALL, || {
        let mut graph = MonoCatGraph::new();
        let leaf = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut top = leaf;
        for _ in 0..DEPTH {
            top = graph.add_node(
                MonoCatNode::CatCompose {
                    outer: leaf,
                    inner: top,
                },
                SourceAnchor::default(),
            );
        }
        let module = MonoCatModule::new(graph);
        let definition = DefId::from_u32(0);
        let mut owners = SecondaryMap::new();
        assign_owner(&module, top, definition, &mut owners);
        let claimed = module
            .graph
            .nodes
            .keys()
            .filter(|node| owners[*node] == Some(definition))
            .count();
        (claimed, module.graph.nodes.len())
    });
    assert_eq!(claimed, nodes, "every node of the chain is claimed");
    println!("CP008_S9A compose_depth={DEPTH} claimed={claimed}");
}

#[test]
fn cp008_s9a_ownership_claims_match_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0x3c6e_f372_fe94_f82bu64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let (mut calls, mut claims) = (0usize, 0usize);
        for round in 0..500 {
            let size = 1 + next(20);
            // Children may name earlier, later, self or absent nodes, so the
            // graphs have shared nodes, cycles and dangling uses.
            let pick =
                |next: &mut dyn FnMut(u64) -> u64| MonoCatId::from_u32(next(size + 2) as u32);
            let mut graph = MonoCatGraph::new();
            for _ in 0..size {
                let node = match next(6) {
                    0 => MonoCatNode::CatIdentity,
                    1 => MonoCatNode::CatCompose {
                        outer: pick(&mut next),
                        inner: pick(&mut next),
                    },
                    2 => MonoCatNode::CatFanout {
                        left: pick(&mut next),
                        right: pick(&mut next),
                    },
                    3 => MonoCatNode::CatCase {
                        left: pick(&mut next),
                        right: pick(&mut next),
                    },
                    4 => MonoCatNode::CatIf {
                        cond: pick(&mut next),
                        then_branch: pick(&mut next),
                        else_branch: pick(&mut next),
                    },
                    _ => MonoCatNode::CatUnit,
                };
                graph.add_node(node, SourceAnchor::default());
            }
            let module = MonoCatModule::new(graph);
            let mut ours = SecondaryMap::new();
            let mut theirs = SecondaryMap::new();
            for _ in 0..next(4) {
                let node = pick(&mut next);
                let prior = Some(DefId::from_u32(next(3) as u32));
                ours[node] = prior;
                theirs[node] = prior;
            }
            let all = |owners: &SecondaryMap<MonoCatId, Option<DefId>>| {
                (0..size + 2)
                    .map(|index| owners[MonoCatId::from_u32(index as u32)])
                    .collect::<Vec<_>>()
            };
            for definition in 0..3u32 {
                let root = pick(&mut next);
                let definition = DefId::from_u32(10 + definition);
                assign_owner(&module, root, definition, &mut ours);
                reference_assign_owner(&module, root, definition, &mut theirs);
                assert_eq!(
                    all(&ours),
                    all(&theirs),
                    "round {round} definition {definition:?}"
                );
                calls += 1;
            }
            claims += all(&ours).iter().filter(|owner| owner.is_some()).count();
        }
        assert!(claims > 0, "claims must be made");
        println!("CP008_S9A ownership calls={calls} claims={claims}");
    });
}

// ---- Reference: the parent's recursive form from 8aed369, only renamed. ----

fn reference_assign_owner(
    module: &MonoCatModule,
    node: MonoCatId,
    definition: DefId,
    owners: &mut SecondaryMap<MonoCatId, Option<DefId>>,
) {
    if owners[node].is_some() {
        return;
    }
    owners[node] = Some(definition);
    if let Some(data) = module.graph.get_node(node) {
        for (child, _) in child_uses(data) {
            reference_assign_owner(module, child, definition, owners);
        }
    }
}
