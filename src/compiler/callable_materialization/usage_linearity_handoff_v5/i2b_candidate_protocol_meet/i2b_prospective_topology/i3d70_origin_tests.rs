//! Change only the projection that selects one of two constructed callables.
//! Each request independently rebuilds and finalizes both route owners.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;
use crate::pcg::ids::MonoCatId;
use crate::structure_graph::StructureGraph;
use cranelift_entity::EntityRef;

fn recipe() -> (MonoCatModule, DefId, MonoCatId, [MonoCatId; 2]) {
    let (mut module, owner) = occurrence_origin_fixture(0);
    let root = module.definitions[owner].root;
    let MonoCatNode::CatCompose {
        outer: consumers,
        inner: constructed_input,
    } = module.graph.nodes[root]
    else {
        panic!("origin owner root");
    };
    let MonoCatNode::CatFanout {
        left: occurrence, ..
    } = module.graph.nodes[consumers]
    else {
        panic!("first traversal occurrence");
    };
    let MonoCatNode::CatCompose {
        outer: traversal,
        inner: traversal_input,
    } = module.graph.nodes[occurrence]
    else {
        panic!("VectorMap occurrence");
    };
    assert!(matches!(
        module.graph.nodes[traversal],
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::VectorMap,
            arity: 2
        }
    ));
    let MonoCatNode::CatFanout { left: callback, .. } = module.graph.nodes[traversal_input] else {
        panic!("traversal callback input");
    };
    let MonoCatNode::CatCompose {
        outer: projection, ..
    } = module.graph.nodes[callback]
    else {
        panic!("callback projection");
    };
    assert!(matches!(
        module.graph.nodes[projection],
        MonoCatNode::CatFst
    ));
    let MonoCatNode::CatFanout { left: pair, .. } = module.graph.nodes[constructed_input] else {
        panic!("constructed input");
    };
    let MonoCatNode::CatFanout { left, right } = module.graph.nodes[pair] else {
        panic!("two constructions");
    };
    for site in [left, right] {
        let MonoCatNode::CatCurry { func, ref captures } = module.graph.nodes[site] else {
            panic!("Curry construction");
        };
        assert_eq!(func, DefId::new(0), "both constructions target one helper");
        assert!(captures.is_empty(), "both constructions have zero captures");
    }
    assert_ne!(left, right, "distinct raw construction sites");
    // Preserve the two evaluated Curry sites and one VectorMap callback. The
    // other two traversal occurrences in the recipe are now unreachable.
    module.graph.nodes[root] = MonoCatNode::CatCompose {
        outer: occurrence,
        inner: constructed_input,
    };
    module.callable_topology = None;
    (module, owner, projection, [left, right])
}

fn requests() -> (Vec<paired_inputs::PairedInput>, [MonoCatId; 2]) {
    let (first, owner, projection, origins) = recipe();
    let mut second = first.clone();
    second.graph.nodes[projection] = MonoCatNode::CatSnd;
    assert!(first.callable_topology.is_none() && second.callable_topology.is_none());
    let differences = first
        .graph
        .nodes
        .iter()
        .zip(second.graph.nodes.iter())
        .filter(|((_, a), (_, b))| a != b)
        .count();
    assert_eq!(differences, 1, "only the fixed projection node changes");
    let mut restored = second.clone();
    restored.graph.nodes[projection] = MonoCatNode::CatFst;
    let structures = StructureGraph::new();
    assert!(
        semantic_authority_parts_preserved_for_test(&first, &structures, &restored, &structures,),
        "all non-origin source authority is equal"
    );
    println!(
        "I3D70_ORIGIN {}",
        serde_json::json!({
            "scope":"raw_input", "cases":["origin_first","origin_second"],
            "construction_sites_distinct":origins[0]!=origins[1],
            "raw_graph_node_differences":differences,
            "same_target":true, "capture_count":0,
            "other_source_authority_equal":true,
        })
    );
    (
        vec![
            paired_inputs::PairedInput::new("origin_first", first, vec![(owner, 1)]),
            paired_inputs::PairedInput::new("origin_second", second, vec![(owner, 1)]),
        ],
        origins,
    )
}

#[test]
fn i3d70_origin_selection_preserves_behavior_and_changes_exact_source() {
    stack512(|| {
        let (requests, origins) = requests();
        assert_ne!(origins[0], origins[1]);
        let values = collect(requests, "I3D70_ORIGIN");
        let (first, second) = (&values[0], &values[1]);
        let a = first.origin.as_ref().expect("first finalized origin");
        let b = second.origin.as_ref().expect("second finalized origin");
        assert_eq!(
            a.construction_node, origins[0],
            "retained first construction"
        );
        assert_eq!(
            b.construction_node, origins[1],
            "retained second construction"
        );
        assert_ne!(a.selected, b.selected, "actual retained origin identities");
        assert_ne!(
            a.construction, b.construction,
            "actual construction witnesses"
        );
        assert_eq!(a.target, b.target, "candidate target");
        assert_eq!(a.protocol, b.protocol, "semantic protocol");
        assert_eq!(a.ordinal, b.ordinal, "candidate ordinal");
        assert_eq!(a.candidate_edges, b.candidate_edges);
        assert_eq!(a.candidate_edges, 1, "one retained callback edge");
        assert_eq!(a.construction_population, b.construction_population);
        assert_eq!(
            a.constructions, b.constructions,
            "complete construction population"
        );
        assert_eq!(a.construction_population, 2, "both constructions retained");
        assert_eq!(a.capture_contracts, b.capture_contracts);
        assert_eq!(
            a.capture_authority, b.capture_authority,
            "complete capture contracts"
        );
        assert_eq!(a.capture_contracts, 2, "two zero-capture contracts");
        assert_eq!(a.usage, b.usage, "frozen usage guarantee");
        assert_eq!(first.graph, second.graph, "I3A graph authority");
        assert_eq!(
            first.behavior, second.behavior,
            "behavior graph, SCC, witness bytes"
        );
        let pairs = matched(first, second);
        assert_eq!(pairs.len(), 2, "construction and helper owners");
        for (owner, a, b) in pairs {
            assert_eq!(a.bytes, b.bytes, "{owner:?}: all nine local identities");
            assert_eq!(
                a.endpoint, b.endpoint,
                "{owner:?}: retained endpoint facts and values"
            );
            assert_eq!(a.failures, b.failures, "{owner:?}: failure metadata");
        }
        for (index, (a, b)) in first.exact.iter().zip(&second.exact).enumerate() {
            assert_ne!(a, b, "exact witness/envelope/final identity {index}");
        }
        for route in 0..2 {
            for channel in f::Channel::ALL {
                let rows = |snapshot: &Snapshot| {
                    snapshot.full[route]
                        .iter()
                        .filter(|row| row.0 == channel)
                        .cloned()
                        .collect::<Vec<_>>()
                };
                assert_eq!(rows(first), rows(second), "{route:?} {channel:?}");
            }
            assert_eq!(
                first.full[route], second.full[route],
                "all 15 channel records"
            );
            println!(
                "I3D70_ORIGIN {}",
                serde_json::json!({
                    "scope":"cross_source", "route":if route==0 {"V4"} else {"V5"},
                    "selected_origin_changed":true, "selected_construction_nodes":[format!("{:?}",origins[0]),format!("{:?}",origins[1])],
                "construction_population":a.construction_population,
                "candidate_edges":a.candidate_edges,
                    "matched_owners":first.locals.len(),
                    "graph_equal":true, "behavior_scc_equal":true,
                    "local_equal":true, "endpoint_equal":true,
                    "full15_equal":true, "exact5_changed":true,
                    "records":first.full[route].len(),
                })
            );
        }
    });
}
