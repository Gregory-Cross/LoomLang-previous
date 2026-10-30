//! CP008-F01 stage 5: the SSA lowerer's callable resolution on a loop. The
//! reference below is the parent's recursive method from 8aed369, made a free
//! function over the module and only renamed.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::{MonoCatDefinition, MonoCatModule};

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

fn definition(root: MonoCatId, kind: DefinitionKind) -> MonoCatDefinition {
    MonoCatDefinition {
        name: "stage5".into(),
        kind,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    }
}

fn reference_callable_return_target(module: &MonoCatModule, definition: DefId) -> Option<DefId> {
    let root = module.definitions.get(definition)?.root;
    match module.graph.get_node(root)? {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        _ => None,
    }
}

fn reference_resolve_callable_definition(
    module: &MonoCatModule,
    current: DefId,
    morphism: MonoCatId,
) -> Option<DefId> {
    match module.graph.get_node(morphism)? {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        MonoCatNode::CatCurrentClosure => Some(current),
        MonoCatNode::CatConstant(_) => module
            .static_definition_targets
            .get(morphism)
            .and_then(|target| *target)
            .and_then(|definition| match module.definitions[definition].kind {
                DefinitionKind::GlobalInitializer => {
                    reference_callable_return_target(module, definition)
                }
                DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
            }),
        MonoCatNode::CatCompose { outer, .. } => {
            reference_resolve_callable_definition(module, current, *outer)
        }
        MonoCatNode::CatEval { closure, arguments } => {
            let mut callable = reference_resolve_callable_definition(module, current, *closure);
            for _ in arguments {
                callable = callable
                    .and_then(|definition| reference_callable_return_target(module, definition));
            }
            callable
        }
        _ => None,
    }
}

/// `layers` alternating compositions and single evaluations over a curried
/// leaf; the three definitions curry each other in a cycle.
fn spine(layers: usize) -> (MonoCatModule, MonoCatId) {
    let mut graph = MonoCatGraph::new();
    let unit = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let mut roots = Vec::new();
    for index in 0..3u32 {
        roots.push(graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::from_u32((index + 1) % 3),
                captures: Default::default(),
            },
            SourceAnchor::Synthetic,
        ));
    }
    let mut top = graph.add_node(
        MonoCatNode::CatCurry {
            func: DefId::from_u32(0),
            captures: Default::default(),
        },
        SourceAnchor::Synthetic,
    );
    for layer in 0..layers {
        let next = if layer % 2 == 0 {
            MonoCatNode::CatCompose {
                outer: top,
                inner: unit,
            }
        } else {
            MonoCatNode::CatEval {
                closure: top,
                arguments: vec![unit].into(),
            }
        };
        top = graph.add_node(next, SourceAnchor::Synthetic);
    }
    let mut module = MonoCatModule::new(graph);
    for root in roots {
        module
            .definitions
            .push(definition(root, DefinitionKind::Closure));
    }
    (module, top)
}

#[test]
fn cp008_s5_ssa_long_closure_spine_resolves_on_a_512_kib_stack() {
    const LAYERS: usize = 200_000;
    let resolved = on_stack(SMALL, || {
        let (module, top) = spine(LAYERS);
        resolve_callable_definition(&module, DefId::from_u32(0), top)
    });
    assert_eq!(resolved, Some(DefId::from_u32((LAYERS as u32 / 2) % 3)));
    println!("CP008_S5 ssa_spine layers={LAYERS} resolved={resolved:?}");
}

#[test]
fn cp008_s5_ssa_resolution_matches_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let (mut found, mut compared) = (0, 0);
        for _ in 0..300 {
            let definitions = 5u64;
            let mut graph = MonoCatGraph::new();
            let unit = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
            let mut targets = Vec::new();
            for _ in 0..50 {
                let earlier = graph.nodes.len() as u64;
                let pick = MonoCatId::from_u32(next(earlier) as u32);
                let node = match next(9) {
                    0 => MonoCatNode::CatCurry {
                        func: DefId::from_u32(next(definitions) as u32),
                        captures: Default::default(),
                    },
                    1 => MonoCatNode::CatFix {
                        func: DefId::from_u32(next(definitions) as u32),
                    },
                    2 => MonoCatNode::CatCurrentClosure,
                    3 => MonoCatNode::CatConstant("1".into()),
                    4 | 5 => MonoCatNode::CatCompose {
                        outer: pick,
                        inner: unit,
                    },
                    6 | 7 => MonoCatNode::CatEval {
                        closure: pick,
                        arguments: (0..next(4)).map(|_| unit).collect(),
                    },
                    _ => MonoCatNode::CatIdentity,
                };
                let constant = matches!(node, MonoCatNode::CatConstant(_));
                let id = graph.add_node(node, SourceAnchor::Synthetic);
                if constant && next(4) != 0 {
                    targets.push((id, DefId::from_u32(next(definitions) as u32)));
                }
            }
            let roots = graph.nodes.len() as u64;
            let mut module = MonoCatModule::new(graph);
            for index in 0..definitions {
                let kind = match index % 3 {
                    0 => DefinitionKind::Function,
                    1 => DefinitionKind::Closure,
                    _ => DefinitionKind::GlobalInitializer,
                };
                let root = MonoCatId::from_u32(next(roots) as u32);
                module.definitions.push(definition(root, kind));
            }
            for (id, target) in targets {
                module.static_definition_targets[id] = Some(target);
            }
            let current = DefId::from_u32(next(definitions) as u32);
            let past = MonoCatId::from_u32(module.graph.nodes.len() as u32);
            for id in module.graph.nodes.keys().chain([past]) {
                let ours = resolve_callable_definition(&module, current, id);
                let theirs = reference_resolve_callable_definition(&module, current, id);
                assert_eq!(ours, theirs, "node {id:?}");
                found += usize::from(ours.is_some());
                compared += 1;
            }
        }
        assert!(found > 0 && found < compared);
        println!("CP008_S5 ssa_resolution compared={compared} resolved={found}");
    });
}
