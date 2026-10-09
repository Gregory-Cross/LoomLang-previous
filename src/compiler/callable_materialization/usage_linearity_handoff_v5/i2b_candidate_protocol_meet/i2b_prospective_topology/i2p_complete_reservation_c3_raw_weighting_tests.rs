//! R1 W-2/W-2p: genuine raw source, independently checked A, and checked CAT.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5 as h5;
use cranelift_entity::EntityRef;
use h5::i2b_candidate_origin::{
    self as origin, CallableCandidateOriginV1, OriginAwareCandidateKnowledgeV1,
};
use serde_json::Value;

fn assert_raw_two_origin_weight(module: &MonoCatModule, owner: DefId, shared_node: bool) {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let ordinals: Vec<_> = module
        .definitions
        .keys()
        .enumerate()
        .map(|(ordinal, definition)| (definition, ordinal as u32))
        .collect();
    let sources = h5::tests::sources(module, &ordinals);
    let shadow = h5::derive_shadow(module, &sources).unwrap();
    let replay = origin::derive_origin_replay(module, &shadow).unwrap();
    origin::independently_reconstruct_origin_replay(module, &shadow, &replay).unwrap();

    let arm_at = |path: &[u16]| {
        let invocation = replay
            .invocations
            .iter()
            .find(|invocation| {
                invocation.owner_definition == owner
                    && invocation.structural_occurrence.as_ref() == path
            })
            .expect("source traversal occurrence");
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &invocation.candidates else {
            panic!("raw callback must remain closed");
        };
        assert_eq!(arms.len(), 1, "one helper arm, not two candidate helpers");
        &arms[0]
    };
    let first = arm_at(&[0, 0, 0]);
    let second = arm_at(&[0, 1, 0, 0]);
    let joined = arm_at(&[0, 1, 1, 0]);
    assert_eq!(first.definition, second.definition);
    assert_eq!(first.definition, joined.definition);
    assert_eq!(first.origins.len(), 1);
    assert_eq!(second.origins.len(), 1);
    assert_eq!(joined.origins.len(), 2);
    assert_ne!(first.origins[0], second.origins[0]);
    assert!(joined.origins.contains(&first.origins[0]));
    assert!(joined.origins.contains(&second.origins[0]));

    let constructions: Vec<_> = joined
        .origins
        .iter()
        .map(|candidate_origin| {
            let CallableCandidateOriginV1::Construction {
                construction,
                produced_definition,
                ..
            } = candidate_origin
            else {
                panic!("raw W-2 origins must be constructions");
            };
            assert_eq!(produced_definition, &joined.candidate);
            let relation = shadow
                .relations
                .constructions
                .iter()
                .find(|relation| &relation.construction == construction)
                .expect("A origin is backed by actual I1 construction authority");
            assert_eq!(relation.owner, owner);
            assert_eq!(relation.helper, joined.definition);
            assert!(matches!(
                &module.graph.nodes[relation.node],
                MonoCatNode::CatCurry { func, .. } if *func == joined.definition
            ));
            relation
        })
        .collect();
    assert_ne!(constructions[0].path, constructions[1].path);
    assert_ne!(constructions[0].construction, constructions[1].construction);
    assert_eq!(
        constructions[0].node == constructions[1].node,
        shared_node,
        "W-2 has two nodes; W-2p has one node at two paths"
    );
    let owner_constructions: Vec<_> = shadow
        .relations
        .constructions
        .iter()
        .filter(|relation| relation.owner == owner)
        .collect();
    assert_eq!(owner_constructions.len(), 2);
    assert!(
        owner_constructions
            .iter()
            .all(|relation| relation.helper == joined.definition)
    );

    // This is the source census plus forward/reverse catalogue check, before
    // diagnostic export. No test supplies L, K, or an evaluator input row.
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: Options::default().scratch_bytes,
    };
    let acquired = acquire(module, None, &mode, &observer, allowance, &hmeta_profile).unwrap();
    let catalogue = catalogue::read_checked(&acquired, &observer, allowance).unwrap();
    let evaluated = catalogue.evaluate(&observer, allowance).unwrap();
    let oracle: Value = serde_json::from_str(&catalogue.oracle_json(&evaluated).unwrap()).unwrap();
    let row = oracle["input"]["definitions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"] == owner.index())
        .expect("checked source-owner catalogue row");
    assert_eq!(row["origin_catalogue"], 2);
    assert_eq!(
        row["max_origin_list"], 2,
        "checked same-helper K must be two"
    );
    assert_eq!(row["traversal_active"], true);
    println!(
        "C3_RAW_WEIGHT control={} owner={} helper={} a_joined_origins={} checked_L={} checked_K={} path_distinct=true shared_node={}",
        if shared_node { "W-2p" } else { "W-2" },
        owner.index(),
        joined.definition.index(),
        joined.origins.len(),
        row["origin_catalogue"],
        row["max_origin_list"],
        shared_node,
    );
}

#[test]
fn c3_w2_raw_same_helper_two_origins_match_checked_catalogue_k2() {
    let (module, owner) = h5::tests::occurrence_origin_fixture(0);
    assert_raw_two_origin_weight(&module, owner, false);
}

#[test]
fn c3_w2p_raw_shared_curry_two_paths_match_checked_catalogue_k2() {
    let (mut module, owner) = h5::tests::occurrence_origin_fixture(0);
    let root = module.definitions[owner].root;
    let MonoCatNode::CatCompose { inner, .. } = &module.graph.nodes[root] else {
        panic!("occurrence fixture source root");
    };
    let MonoCatNode::CatFanout { left: pair, .. } = &module.graph.nodes[*inner] else {
        panic!("occurrence fixture constructed input");
    };
    let pair = *pair;
    let MonoCatNode::CatFanout { left, right } = &module.graph.nodes[pair] else {
        panic!("occurrence fixture construction pair");
    };
    let (left, right) = (*left, *right);
    assert_ne!(left, right);
    assert!(matches!(
        &module.graph.nodes[left],
        MonoCatNode::CatCurry { .. }
    ));
    assert!(matches!(
        &module.graph.nodes[right],
        MonoCatNode::CatCurry { .. }
    ));
    let old_v4 = module
        .callable_topology
        .as_ref()
        .unwrap()
        .canonical_bytes()
        .to_vec();
    let MonoCatNode::CatFanout { right, .. } = &mut module.graph.nodes[pair] else {
        unreachable!();
    };
    *right = left;
    module.callable_topology = Some(build_topology(&module).unwrap());
    assert_ne!(
        module.callable_topology.as_ref().unwrap().canonical_bytes(),
        old_v4
    );
    assert_raw_two_origin_weight(&module, owner, true);
}
