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

// SOURCE: Each pair below starts from two complete RAW recipes. Both routes
// independently acquire and check their owners before any equality assertion.
fn rc2_same_operation_different_source(one: &Snapshot, two: &Snapshot) {
    assert_eq!(one.graph, two.graph);
    assert_eq!(one.behavior, two.behavior);
    let pairs = matched(one, two);
    assert!(!pairs.is_empty());
    for (owner, a, b) in pairs {
        assert_eq!(a, b, "complete native local product for {owner:?}");
    }
    for (index, (a, b)) in one.exact.iter().zip(&two.exact).enumerate() {
        assert_ne!(a, b, "exact source / binding / final product {index}");
    }
    for route in 0..2 {
        assert!(!one.full[route].is_empty());
        assert_eq!(
            one.full[route], two.full[route],
            "all full operational channels on route {route}"
        );
    }
}

#[test]
fn rc2_c9_x7_x49a_origin_pair_keeps_all_nine_local_stages_and_final_binding_changes() {
    stack512(|| {
        let (raw, sites) = requests();
        assert_ne!(sites[0], sites[1]);
        let values = collect(raw, "RC2_ORIGIN");
        let (one, two) = (&values[0], &values[1]);
        let a = one.origin.as_ref().unwrap();
        let b = two.origin.as_ref().unwrap();
        assert_ne!(a.selected, b.selected);
        assert_eq!(a.target, b.target);
        assert_eq!(a.protocol, b.protocol);
        assert_eq!(a.usage, b.usage);
        assert_eq!(a.capture_authority, b.capture_authority);
        rc2_same_operation_different_source(one, two);
    });
}

#[test]
fn rc2_c9_x9_x49c_capture_provenance_pair_keeps_full_operation_through_finalization() {
    stack512(|| {
        let raw = provenance_requests();
        assert_eq!(raw.len(), 2);
        assert_ne!(
            raw[0].module.capture_source_authorities,
            raw[1].module.capture_source_authorities
        );
        assert!(
            raw[0]
                .module
                .graph
                .nodes
                .iter()
                .eq(raw[1].module.graph.nodes.iter())
        );
        let values = collect(raw, "RC2_CAPTURE_PROVENANCE");
        construction_resource(&values[0], 1);
        construction_resource(&values[1], 1);
        rc2_same_operation_different_source(&values[0], &values[1]);
        rc2_excluded_constant_payload_preserves_operational_records();
    });
}

#[test]
fn rc2_c9_allowed_capture_count_is_observable_and_preserves_unaffected_helper() {
    stack512(|| {
        let values = collect(count_requests(), "RC2_CAPTURE_COUNT");
        let (one, two) = (&values[0], &values[1]);
        assert_eq!(one.behavior, two.behavior);
        assert_eq!(one.graph, two.graph);
        construction_resource(one, 1);
        construction_resource(two, 2);
        let pairs = matched(one, two);
        assert_eq!(pairs.len(), 2);
        for (owner, a, b) in pairs {
            assert_eq!(
                a.bytes[..2],
                b.bytes[..2],
                "I3A reads behavior, not construction resources"
            );
            if owner == &one.owner {
                for stage in 2..STAGES.len() {
                    assert_ne!(
                        a.bytes[stage], b.bytes[stage],
                        "allowed resource input lost at {}",
                        STAGES[stage]
                    );
                }
                assert_ne!(a.endpoint, b.endpoint);
                assert_eq!(a.failures, b.failures);
            } else {
                assert_eq!(a, b, "unaffected helper");
            }
        }
        for route in 0..2 {
            assert_eq!(resource_changes(one, two, route).len(), 1);
        }
    });
}

// SOURCE: These raw scalar recipes declare one callable owner and no Curry helper.
// Keep the Curry path's two-owner census through its unchanged entry points.
fn rc2_collect_single_owner(
    requests: Vec<paired_inputs::PairedInput>,
    label: &str,
) -> Vec<Snapshot> {
    assert_eq!(requests.len(), 2, "{label}: scalar source pair");
    for request in &requests {
        assert_eq!(
            request.module.definitions.len(),
            1,
            "{label}: raw scalar definition census"
        );
        assert_eq!(request.ordinals.len(), 1, "{label}: scalar selected owner");
        assert_eq!(
            request.module.entry_point,
            Some(request.ordinals[0].0),
            "{label}: scalar entry owner"
        );
    }
    collect_with_owner_count(requests, label, 1)
}

fn rc2_primitive_request(case: &'static str, primitive: PrimitiveId) -> paired_inputs::PairedInput {
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    let mut graph = MonoCatGraph::new();
    assert_eq!(primitive.semantic_arity(), 2);
    let root = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    graph.mark_as_root(root);
    let mut module = MonoCatModule::new(graph);
    let owner = module.definitions.push(MonoCatDefinition {
        name: "rc2.primitive".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 2,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            i64_object, i64_object
        ]));
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[owner] = Some(protocol);
    module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: pair,
        target: i64_object,
    });
    module.exports.push(owner);
    module.entry_point = Some(owner);
    assert!(module.callable_topology.is_none());
    paired_inputs::PairedInput::new(case, module, vec![(owner, 1)])
}

#[test]
fn rc2_c9_allowed_primitive_failure_semantics_are_not_erased_by_equal_call_behavior() {
    stack512(|| {
        let raw = vec![
            rc2_primitive_request("rc2_wrapping", PrimitiveId::I64AddWrapping),
            rc2_primitive_request("rc2_division", PrimitiveId::I64DivChecked),
        ];
        let values = rc2_collect_single_owner(raw, "RC2_PRIMITIVE");
        let (one, two) = (&values[0], &values[1]);
        assert_eq!(one.behavior, two.behavior);
        assert_eq!(one.graph, two.graph);
        let pairs = matched(one, two);
        assert_eq!(pairs.len(), 1);
        let (_, a, b) = pairs[0];
        assert_eq!(a.bytes[..2], b.bytes[..2]);
        for stage in 2..STAGES.len() {
            assert_ne!(
                a.bytes[stage], b.bytes[stage],
                "primitive input erased at {}",
                STAGES[stage]
            );
        }
        assert_ne!(a.endpoint, b.endpoint);
        assert_ne!(a.failures, b.failures);
        for route in 0..2 {
            assert_ne!(one.full[route], two.full[route]);
        }
        assert_ne!(
            one.exact[4], two.exact[4],
            "final identity must bind distinct source and operation"
        );
        rc2_allowed_iterate_semantic_shape_is_observable();
        rc2_allowed_structural_child_order_is_observable();
    });
}

#[test]
fn rc2_c9_x29_reminted_comparison_reports_leave_owners_and_projections_unchanged() {
    stack512(|| {
        rc2_assert_production_final_binding();
        let cases =
            paired_inputs::visit_requests(provenance_requests(), |request, v4, v5, bridge, _| {
                rc2_assert_final_source_binding(v5);
                let v4_identity = v4.program_identity_bytes().to_vec();
                let v4_manifest = v4.evidence_manifest_bytes().to_vec();
                let v5_manifest = v5.evidence_manifest().to_vec();
                let before = native(request, v5)?;
                let mut previous: Option<[FullRows; 2]> = None;
                for _ in 0..2 {
                    let view = V5View::new(v5, bridge);
                    let mut meter = c::Meter::new(c::Limits::default());
                    let relation = f::Correspondence::from_v5(&view, &mut meter)
                        .map_err(|e| format!("{e:?}"))?;
                    let mut left = v4
                        .full_projection(&relation, &mut meter)
                        .map_err(|e| format!("{e:?}"))?;
                    let mut right = view
                        .full_projection(&relation, &mut meter)
                        .map_err(|e| format!("{e:?}"))?;
                    let rows = [&left, &right].map(|p| {
                        p.records
                            .iter()
                            .map(|r| (r.channel, r.key.clone(), r.value.clone()))
                            .collect::<FullRows>()
                    });
                    assert!(rows.iter().all(|r| !r.is_empty()));
                    if let Some(previous) = &previous {
                        assert_eq!(previous, &rows);
                    }
                    let report = f::compare(&mut left, &mut right, &mut meter)
                        .map_err(|e| format!("{e:?}"))?;
                    assert!(report.equivalent && report.canonical_equal);
                    let after = native(request, v5)?;
                    assert_eq!(v4_identity, v4.program_identity_bytes());
                    assert_eq!(v4_manifest, v4.evidence_manifest_bytes());
                    assert_eq!(v5_manifest, v5.evidence_manifest());
                    assert_eq!(before.exact, after.exact);
                    assert_eq!(before.graph, after.graph);
                    assert_eq!(before.behavior, after.behavior);
                    assert_eq!(before.locals, after.locals);
                    previous = Some(rows);
                }
                Ok(())
            });
        assert_eq!(cases.len(), 2);
        for case in cases {
            assert!(
                case.paired
                    && case.v4_error.is_none()
                    && case.v5_error.is_none()
                    && case.binding_error.is_none()
                    && case.consumer_error.is_none(),
                "{case:?}"
            );
        }
    });
}

// SOURCE: An independent framing reader checks the actual FINAL first authority,
// then S4 -> complete P binding -> complete X and B. No encoder or substring
// search supplies the expected frame boundaries.
fn rc2_assert_final_source_binding(finalized: &Finalized) {
    fn take<'a>(input: &mut &'a [u8], n: usize) -> &'a [u8] {
        assert!(n <= input.len());
        let (head, rest) = input.split_at(n);
        *input = rest;
        head
    }
    fn framed<'a>(input: &mut &'a [u8]) -> &'a [u8] {
        let n = u64::from_le_bytes(take(input, 8).try_into().unwrap());
        take(input, usize::try_from(n).unwrap())
    }
    let b = &finalized.predecessor;
    let endpoint = &b.predecessor.predecessor;
    let resolved = &endpoint.predecessor;
    let ea2 = &resolved.predecessor;
    let prepared = &ea2.preparation.inputs.predecessor;
    let c = &prepared.candidate;
    let mode = c.callable_source.core.identity.mode();
    let mut program = finalized.program_identity();
    let domain = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_FINAL_PROGRAM\0V1";
    assert_eq!(take(&mut program, domain.len()), domain);
    assert_eq!(take(&mut program, 2), 1u16.to_le_bytes());
    let mut source = framed(&mut program);
    assert_eq!(source, prepared.source_binding.bytes.as_ref());
    let domain = b"LOOM\0EFFECT_AUDIT\0V5_SOURCE_BINDING\0V4";
    assert_eq!(take(&mut source, domain.len()), domain);
    assert_eq!(take(&mut source, 2), 4u16.to_le_bytes());
    let mut binding = framed(&mut source);
    assert!(source.is_empty(), "S4 has an unbound suffix");
    assert_eq!(
        binding,
        c.source_behavior_binding.identity.canonical_bytes()
    );
    let domain = SourceBehaviorBindingRootV1::domain(mode);
    assert_eq!(take(&mut binding, domain.len()), domain);
    let schema: u32 = match mode {
        EntryDerivationModeV1::Baseline => 1,
        EntryDerivationModeV1::EntryV1 => 2,
    };
    assert_eq!(take(&mut binding, 4), schema.to_le_bytes());
    assert_eq!(
        framed(&mut binding),
        c.exact_witness.identity.canonical_bytes()
    );
    assert_eq!(
        framed(&mut binding),
        c.behavior_witness.identity.canonical_bytes()
    );
    assert!(binding.is_empty(), "P binding has an unbound suffix");
}

fn rc2_iterate_shape_request(case: &'static str, boolean: bool) -> paired_inputs::PairedInput {
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    let mut graph = MonoCatGraph::new();
    let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
    let step = graph.add_node(
        MonoCatNode::CatCompose {
            inner: identity,
            outer: inr,
        },
        SourceAnchor::Synthetic,
    );
    let root = graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: 0,
        },
        SourceAnchor::Synthetic,
    );
    graph.mark_as_root(root);
    let mut module = MonoCatModule::new(graph);
    let owner = module.definitions.push(MonoCatDefinition {
        name: "rc2.iterate-shape".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let state = module.callable_signatures.objects.push(if boolean {
        SemanticObject::Bool
    } else {
        SemanticObject::I64
    });
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec::smallvec![state, state]));
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: state,
        codomain: state,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[owner] = Some(protocol);
    module.callable_signatures.outputs_by_definition[owner] = Some(state);
    for node in [identity, root] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: state,
            target: state,
        });
    }
    for node in [inr, step] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: state,
            target: sum,
        });
    }
    module.exports.push(owner);
    module.entry_point = Some(owner);
    paired_inputs::PairedInput::new(case, module, vec![(owner, 1)])
}

fn rc2_allowed_iterate_semantic_shape_is_observable() {
    let values = rc2_collect_single_owner(
        vec![
            rc2_iterate_shape_request("rc2_iterate_i64", false),
            rc2_iterate_shape_request("rc2_iterate_bool", true),
        ],
        "RC2_ITERATE_SHAPE",
    );
    let (one, two) = (&values[0], &values[1]);
    assert_eq!(one.behavior, two.behavior);
    assert_eq!(one.graph, two.graph);
    let pairs = matched(one, two);
    assert_eq!(pairs.len(), 1);
    let (_, a, b) = pairs[0];
    assert_eq!(a.bytes[..2], b.bytes[..2]);
    for stage in [4, 5, 6, 8] {
        assert_ne!(
            a.bytes[stage], b.bytes[stage],
            "semantic control shape erased at {}",
            STAGES[stage]
        );
    }
    assert_ne!(one.exact[4], two.exact[4]);
}

fn rc2_assert_production_final_binding() {
    let source = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::source_eligibility::typed_positive_for_i3a("forward_call");
    let mut session = PrivateI2paConstructionSessionV1::entry(source);
    session.derivation_profile = session.derivation_profile.with_invocation_v2();
    let mut observed = None;
    let finalized = paired_inputs::finalize_v5(
        session,
        &paired_inputs::ClaimRequest::NoExplicitClaims,
        Limits::default(),
        &mut observed,
    )
    .unwrap();
    let observed = observed.unwrap();
    assert!(observed.claims_sealed);
    assert!(observed.installed_claims.is_empty());
    rc2_assert_final_source_binding(&finalized);
    println!(
        "RC2_FINAL_SOURCE route=Production entry=EntryV1 fixture_mode=false source=forward_call complete_X_B_frames=checked"
    );
}

fn rc2_order_request(case: &'static str, divide_first: bool) -> paired_inputs::PairedInput {
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    let mut request = rc2_primitive_request(case, PrimitiveId::I64AddWrapping);
    let owner = request.ordinals[0].0;
    let module = &mut request.module;
    let old_protocol = module.callable_signatures.by_definition[owner].unwrap();
    let input = module
        .callable_signatures
        .semantic(old_protocol)
        .unwrap()
        .domain;
    let i64_object = module.callable_signatures.outputs_by_definition[owner].unwrap();
    assert!(matches!(
        module.callable_signatures.objects[input],
        SemanticObject::Product(_)
    ));
    let division = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64DivChecked,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let addition = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddChecked,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let (left, right) = if divide_first {
        (division, addition)
    } else {
        (addition, division)
    };
    let root = module.graph.add_node(
        MonoCatNode::CatFanout { left, right },
        SourceAnchor::Synthetic,
    );
    module.graph.roots.clear();
    module.graph.mark_as_root(root);
    module.definitions[owner].root = root;
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: input,
        codomain: input,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[owner] = Some(protocol);
    module.callable_signatures.outputs_by_definition[owner] = Some(input);
    for node in [division, addition] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: input,
            target: i64_object,
        });
    }
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: input,
        target: input,
    });
    request
}

fn rc2_allowed_structural_child_order_is_observable() {
    let values = rc2_collect_single_owner(
        vec![
            rc2_order_request("rc2_division_then_addition", true),
            rc2_order_request("rc2_addition_then_division", false),
        ],
        "RC2_CHILD_ORDER",
    );
    let (one, two) = (&values[0], &values[1]);
    assert_eq!(one.behavior, two.behavior);
    assert_eq!(one.graph, two.graph);
    let pairs = matched(one, two);
    assert_eq!(pairs.len(), 1);
    let (_, a, b) = pairs[0];
    assert_eq!(a.bytes[..2], b.bytes[..2]);
    for stage in 2..STAGES.len() {
        assert_ne!(
            a.bytes[stage], b.bytes[stage],
            "ordered local meaning erased at {}",
            STAGES[stage]
        );
    }
    assert_ne!(a.endpoint, b.endpoint);
    for route in 0..2 {
        assert_ne!(one.full[route], two.full[route]);
    }
    assert_ne!(one.exact[4], two.exact[4]);
}

fn rc2_excluded_constant_payload_preserves_operational_records() {
    let raw = [("rc2_constant_zero", "0"), ("rc2_constant_one", "1")]
        .into_iter()
        .map(|(case, value)| {
            let mut request = rc2_primitive_request(case, PrimitiveId::I64AddWrapping);
            let owner = request.ordinals[0].0;
            let root = request.module.definitions[owner].root;
            request.module.graph.nodes[root] = MonoCatNode::CatConstant(value.into());
            request
        })
        .collect();
    let values = rc2_collect_single_owner(raw, "RC2_CONSTANT_PAYLOAD");
    let (one, two) = (&values[0], &values[1]);
    assert_eq!(one.graph, two.graph);
    assert_eq!(one.behavior, two.behavior);
    for (owner, a, b) in matched(one, two) {
        assert_eq!(
            a, b,
            "constant payload leaked into local operation for {owner:?}"
        );
    }
    for route in 0..2 {
        assert_eq!(one.full[route], two.full[route]);
    }
    // CUT5.1's X is the complete frozen V5 semantic source, not an arbitrary
    // MonoCat body dump. This constant payload need not change a V5 source
    // family. Source/final differences are required separately for X7/X9 pairs.
    println!(
        "RC2_CONSTANT_PAYLOAD operation=equal exact_witness_scope=frozen_V5_semantic_families"
    );
}
