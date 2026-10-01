//! EI65 V4 completed-control membership controls; no equivalence certificate.
use super::*;
use crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit;
use crate::compiler::effect_resolution::effect_endpoint::propagation as source_propagation;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
};
use crate::pcg::ids::{CallableEntrySignatureId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::EntityRef;
use smallvec::smallvec;

fn add_definition(module: &mut MonoCatModule, root: MonoCatId, closure: bool) -> DefId {
    module.graph.mark_as_root(root);
    module.definitions.push(MonoCatDefinition {
        name: if closure {
            "ei65.callback"
        } else {
            "ei65.owner"
        }
        .into(),
        kind: if closure {
            DefinitionKind::Closure
        } else {
            DefinitionKind::Function
        },
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    })
}

fn declare(
    module: &mut MonoCatModule,
    definition: DefId,
    domain: SemanticObjectId,
    codomain: SemanticObjectId,
) -> CallableEntrySignatureId {
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain,
        codomain,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(protocol);
    module.callable_signatures.outputs_by_definition[definition] = Some(codomain);
    protocol
}

fn annotate(
    module: &mut MonoCatModule,
    node: MonoCatId,
    source: SemanticObjectId,
    target: SemanticObjectId,
) {
    module.node_semantic_signatures[node] = Some(SemanticMorphismSignature { source, target });
}

fn negation(checked: bool) -> MonoCatNode {
    MonoCatNode::CatPrimitive {
        primitive: if checked {
            PrimitiveId::I64NegChecked
        } else {
            PrimitiveId::I64NegWrapping
        },
        arity: 1,
    }
}

// Both failure locations are constructed before materialization. The shared
// variant reuses one Iterate node at two distinct owner occurrence paths.
fn iterate_ready(
    step_checked: bool,
    enclosing_checked: bool,
    shared: bool,
) -> Ea3eReadyOperationalProgram {
    let mut graph = MonoCatGraph::new();
    let prefix = graph.add_node(negation(enclosing_checked), SourceAnchor::Synthetic);
    let step_local = graph.add_node(negation(step_checked), SourceAnchor::Synthetic);
    let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
    let step = graph.add_node(
        MonoCatNode::CatCompose {
            inner: step_local,
            outer: inr,
        },
        SourceAnchor::Synthetic,
    );
    let iterate = graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: 0,
        },
        SourceAnchor::Synthetic,
    );
    let tail = if shared {
        graph.add_node(
            MonoCatNode::CatFanout {
                left: iterate,
                right: iterate,
            },
            SourceAnchor::Synthetic,
        )
    } else {
        iterate
    };
    let root = graph.add_node(
        MonoCatNode::CatCompose {
            inner: prefix,
            outer: tail,
        },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, root, false);
    module.exports.push(owner);
    module.entry_point = Some(owner);
    let state = module.callable_signatures.objects.push(SemanticObject::I64);
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec![state, state]));
    let output = if shared {
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![state, state]))
    } else {
        state
    };
    declare(&mut module, owner, state, output);
    for node in [prefix, step_local, iterate] {
        annotate(&mut module, node, state, state);
    }
    for node in [inr, step] {
        annotate(&mut module, node, state, sum);
    }
    for node in [tail, root] {
        annotate(&mut module, node, state, output);
    }
    resolve_source(publish_pretyped_fixture_for_effect_audit(module).unwrap())
}

// Adapt the existing nested traversal/Iterate fixture, adding a real checked
// callback and an explicit injection after traversal in the Iterate step.
fn nested_ready(checked: bool) -> Ea3eReadyOperationalProgram {
    let mut graph = MonoCatGraph::new();
    let helper_root = graph.add_node(negation(checked), SourceAnchor::Synthetic);
    let callback = graph.add_node(
        MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![],
        },
        SourceAnchor::Synthetic,
    );
    let state_node = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let initial = graph.add_node(
        MonoCatNode::CatFanout {
            left: callback,
            right: state_node,
        },
        SourceAnchor::Synthetic,
    );
    let traversal = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::OptionMap,
            arity: PrimitiveId::OptionMap.semantic_arity(),
        },
        SourceAnchor::Synthetic,
    );
    let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
    let step = graph.add_node(
        MonoCatNode::CatCompose {
            inner: traversal,
            outer: inr,
        },
        SourceAnchor::Synthetic,
    );
    let iterate = graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: 1,
        },
        SourceAnchor::Synthetic,
    );
    let root = graph.add_node(
        MonoCatNode::CatCompose {
            inner: initial,
            outer: iterate,
        },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let helper = add_definition(&mut module, helper_root, true);
    let owner = add_definition(&mut module, root, false);
    module.exports.extend([helper, owner]);
    module.entry_point = Some(owner);
    let state = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = declare(&mut module, helper, state, state);
    declare(&mut module, owner, state, state);
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    let input = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![callable, state]));
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec![state, state]));
    for node in [helper_root, state_node, root] {
        annotate(&mut module, node, state, state);
    }
    annotate(&mut module, callback, state, callable);
    annotate(&mut module, initial, state, input);
    annotate(&mut module, traversal, input, state);
    annotate(&mut module, inr, state, sum);
    annotate(&mut module, step, input, sum);
    annotate(&mut module, iterate, input, state);
    resolve_source(publish_pretyped_fixture_for_effect_audit(module).unwrap())
}

fn expected(known: &[RecoverableFailureIdentity], unknown: bool) -> DefinitionMayFailureIndex {
    let mut cases = known.to_vec();
    cases.sort();
    DefinitionMayFailureIndex {
        known_cases: cases.into_boxed_slice(),
        contains_unknown: unknown,
    }
}

// Compare the completed private B core to its retained typed source, including
// independent forward/reverse completed-control reconstruction. Extended
// closure callable values are deliberately never used as the callable oracle.
fn preserved_controls(
    ea3e: &Ea3eReadyOperationalProgram,
) -> Vec<(ResolvedControlKind, DefinitionMayFailureIndex)> {
    let core = behavior_core(ea3e);
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    let coordinates = reconstruct_behavior_coordinates(ea3e, &mut meter).unwrap();
    let source = reconstruct_failure_closure(ea3e, &mut meter, false).unwrap();
    let forward = control_failure::reconstruct(ea3e, &mut meter, false).unwrap();
    let reverse = control_failure::reconstruct(ea3e, &mut meter, true).unwrap();
    let mut controls = Vec::new();
    let mut callables = 0;
    for vertex in core.graph.vertices.iter() {
        match vertex.local {
            BehaviorLocalAnchor::Callable(definition) => {
                callables += 1;
                let retained = ea3e
                    .propagation
                    .refined
                    .definitions
                    .iter()
                    .find(|r| r.definition == definition)
                    .unwrap();
                assert_eq!(vertex.may_failure, retained.may_failure);
                assert_eq!(
                    vertex.may_failure,
                    failure_index(&source, vertex.local, &mut meter).unwrap()
                );
                assert_eq!(
                    vertex.refined_summary_bytes,
                    encode_operational_summary_b(&retained.operational).unwrap()
                );
                assert_eq!(
                    vertex.endpoint_outcome_bytes,
                    endpoint_outcome_for_definition(ea3e, definition).unwrap()
                );
                assert_eq!(
                    vertex.completeness,
                    complete_projection(
                        ea3e,
                        &coordinates,
                        &retained.operational,
                        &retained.completeness
                    )
                    .unwrap()
                );
            }
            BehaviorLocalAnchor::Control(equation) => {
                let original =
                    source_propagation::control_projection(&ea3e.propagation.base, equation)
                        .unwrap();
                assert_eq!(
                    vertex.refined_summary_bytes,
                    encode_operational_summary_b(&original.summary).unwrap()
                );
                assert_eq!(
                    vertex.endpoint_outcome_bytes,
                    endpoint_outcome_for_control(ea3e, equation).unwrap()
                );
                assert_eq!(
                    vertex.completeness,
                    complete_projection(
                        ea3e,
                        &coordinates,
                        &original.summary,
                        &original.completeness
                    )
                    .unwrap()
                );
                for closure in [forward.as_ref().unwrap(), reverse.as_ref().unwrap()] {
                    assert_eq!(
                        vertex.may_failure,
                        failure_index(closure, vertex.local, &mut meter).unwrap()
                    );
                }
                let CompletedBehaviorCoordinateKind::ControlEquation { kind, .. } =
                    &vertex.coordinate.kind
                else {
                    panic!("control kind lost")
                };
                controls.push((*kind, vertex.may_failure.clone()));
            }
        }
    }
    assert_eq!(callables, ea3e.propagation.refined.definitions.len());
    assert_eq!(
        controls.len(),
        ea3e.propagation
            .base
            .source_binding
            .snapshot
            .control_dependencies
            .len()
    );
    controls
}

#[test]
fn ei65_control_free_source_has_no_extended_closure() {
    let ea3e = ea3e_identity();
    for reverse in [false, true] {
        assert!(
            control_failure::reconstruct(
                &ea3e,
                &mut Ea4bMeter::new(Ea4bBudgets::default()),
                reverse
            )
            .unwrap()
            .is_none()
        );
    }
    assert!(preserved_controls(&ea3e).is_empty());
}

#[test]
fn ei65_control_iterate_uses_exact_step_not_enclosing_failure() {
    for (step_checked, enclosing_checked) in [(false, true), (true, false)] {
        let ea3e = iterate_ready(step_checked, enclosing_checked, false);
        let controls = preserved_controls(&ea3e);
        assert_eq!(controls.len(), 1);
        assert_eq!(controls[0].0, ResolvedControlKind::Iterate);
        let cases = if step_checked {
            vec![RecoverableFailureIdentity::IntegerOverflow]
        } else {
            vec![]
        };
        assert_eq!(controls[0].1, expected(&cases, false));
        // Either location gives the enclosing callable overflow membership.
        assert_eq!(
            ea3e.propagation.refined.definitions[0].may_failure,
            expected(&[RecoverableFailureIdentity::IntegerOverflow], false)
        );
        validate_ea4b_session(&complete(ea3e)).unwrap();
    }
}

#[test]
fn ei65_control_shared_iterate_occurrences_remain_distinct() {
    for checked in [false, true] {
        let ea3e = iterate_ready(checked, !checked, true);
        let controls = preserved_controls(&ea3e);
        assert_eq!(controls.len(), 2);
        // Equal failure contributions cannot prove occurrence selection. Query
        // each freshly encoded step and inspect the exact original topology pair.
        let p = &ea3e.propagation;
        let snapshot = &p.base.source_binding.snapshot;
        let definitions =
            crate::compiler::effect_resolution::effect_endpoint::stable_definition_identities(
                snapshot,
            )
            .unwrap();
        let index =
            failure_closure::CoordinateIndex::build(&p.topology, &mut |_| Ok::<_, ()>(())).unwrap();
        let mut actual = Vec::new();
        let mut expected_pairs = Vec::new();
        for manifest in snapshot.control_dependencies.iter() {
            let CurrentControlManifest::Iterate(iterate) = manifest else {
                panic!("shared Iterate source")
            };
            let source = PropagatedLocalAnchor::ControlEquation(iterate.equation);
            let path = source_propagation::iterate_root_path(iterate, &definitions).unwrap();
            let target = PropagatedLocalAnchor::Expression {
                expression: iterate.step_expression,
                access_path: path,
            };
            let source_index = p
                .topology
                .coordinates
                .iter()
                .position(|v| v.local == source)
                .unwrap();
            let target_index = p
                .topology
                .coordinates
                .iter()
                .position(|v| v.local == target)
                .unwrap();
            expected_pairs.push((source_index, target_index));
            control_failure::push_edge(
                &index,
                &mut actual,
                source,
                target,
                &mut Ea4bMeter::new(Ea4bBudgets::default()),
            )
            .unwrap();
        }
        assert_eq!(actual, expected_pairs);
        assert_eq!(
            actual
                .iter()
                .map(|pair| pair.1)
                .collect::<BTreeSet<_>>()
                .len(),
            2
        );
        let core = behavior_core(&ea3e);
        let coordinates = core
            .graph
            .vertices
            .iter()
            .filter(|v| matches!(v.local, BehaviorLocalAnchor::Control(_)))
            .map(|v| v.coordinate.canonical_bytes.as_ref())
            .collect::<BTreeSet<_>>();
        assert_eq!(coordinates.len(), 2);
        let cases = if checked {
            vec![RecoverableFailureIdentity::IntegerOverflow]
        } else {
            vec![]
        };
        for (kind, index) in controls {
            assert_eq!(kind, ResolvedControlKind::Iterate);
            assert_eq!(index, expected(&cases, false));
        }
    }
}

#[test]
fn ei65_control_nested_callback_flows_to_traversal_and_iterate() {
    for checked in [false, true] {
        let ea3e = nested_ready(checked);
        let controls = preserved_controls(&ea3e);
        assert_eq!(controls.len(), 2);
        assert!(
            controls
                .iter()
                .any(|(kind, _)| *kind == ResolvedControlKind::OptionMap)
        );
        assert!(
            controls
                .iter()
                .any(|(kind, _)| *kind == ResolvedControlKind::Iterate)
        );
        let cases = if checked {
            vec![RecoverableFailureIdentity::IntegerOverflow]
        } else {
            vec![]
        };
        for (_, index) in controls {
            assert_eq!(index, expected(&cases, false));
        }
    }
}

#[test]
fn ei65_control_open_explicit_and_maximal_unknown_stay_distinct() {
    for primitive in [PrimitiveId::OptionMap, PrimitiveId::VectorMap] {
        for explicit in [false, true] {
            let (source, protocol, _) =
                recursive_tests::materialized_ea3d_open_traversal_program(primitive);
            let bound = explicit.then(OperationalSummary::total_and_observation_free);
            let outcome =
                recursive_tests::prepare_ea3d_outcome_with_bound(source, protocol, bound.as_ref());
            let ea3d = crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap();
            let ea3e = crate::compiler::effect_resolution::resolve_ea3e(ea3d).unwrap();
            let controls = preserved_controls(&ea3e);
            assert_eq!(controls.len(), 1);
            let cases = if primitive == PrimitiveId::VectorMap {
                vec![RecoverableFailureIdentity::AllocationFailure]
            } else {
                vec![]
            };
            assert_eq!(controls[0].1, expected(&cases, !explicit));
        }
    }
}

#[test]
fn ei65_control_borrowed_extra_dependency_cuts_only_proven_unreachable() {
    let ea3e = iterate_ready(false, true, false);
    let p = &ea3e.propagation;
    let control = &p.topology.controls[0];
    let root = p.topology.definitions[0].root;
    let sequence = p
        .topology
        .sequences
        .iter()
        .find(|s| s.sequence == root)
        .unwrap();
    let checked = sequence.ordered_children[0];
    let equation = match p.topology.coordinates[control.equation.index()].local {
        PropagatedLocalAnchor::ControlEquation(value) => value,
        _ => panic!("wrong control anchor"),
    };
    let standard =
        reconstruct_failure_closure(&ea3e, &mut Ea4bMeter::new(Ea4bBudgets::default()), false)
            .unwrap();
    assert_eq!(
        standard
            .index::<()>(
                &PropagatedLocalAnchor::ControlEquation(equation),
                &mut |_| Ok(())
            )
            .unwrap(),
        expected(&[], false)
    );
    // Deliberately injected engine operand, NOT an admitted completed-control
    // edge: the actual helper must exclude this enclosing checked prefix.
    // These cloned facts never enter a publishable owner or transaction.
    for reverse in [false, true] {
        for unreachable in [false, true] {
            let mut facts = p.facts.clone();
            facts.records[checked.index()].reachability = if unreachable {
                PropagatedReachability::ProvenUnreachable(source_propagation::unreachable_key(
                    &p.topology.coordinates[checked.index()].stable,
                ))
            } else {
                PropagatedReachability::Unknown
            };
            let closure = failure_closure::reconstruct_with_dependencies::<()>(
                &p.base,
                failure_closure::CoordinateIndex::build(&p.topology, &mut |_| Ok::<_, ()>(()))
                    .unwrap(),
                &facts,
                &[(control.equation.index(), checked.index())],
                reverse,
                &mut |_| Ok(()),
            )
            .unwrap();
            let index = closure
                .index::<()>(
                    &PropagatedLocalAnchor::ControlEquation(equation),
                    &mut |_| Ok(()),
                )
                .unwrap();
            let cases = if unreachable {
                vec![]
            } else {
                vec![RecoverableFailureIdentity::IntegerOverflow]
            };
            assert_eq!(index, expected(&cases, false));
        }
    }
    assert_eq!(preserved_controls(&ea3e)[0].1, expected(&[], false));
}

#[path = "seed_route_tests.rs"]
mod seed_route_tests;
