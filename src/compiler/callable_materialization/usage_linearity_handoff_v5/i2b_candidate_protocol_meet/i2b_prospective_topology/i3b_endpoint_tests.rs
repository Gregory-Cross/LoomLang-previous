use super::super::super::super::super::super::super as p;
use super::super::super::super::super::super::super::super::tests::{
    DirectFixtureKind, direct_fixture, many_parallel_direct_fixture,
};
use super::super::super::super::super::super::tests::{Custody, fixture, stack512, textual};
use super::super::tests::{nontrivial_chain, resolve};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::{
    opposite_candidate_order_fixture, static_reference_origin_fixture,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::{SemanticMorphismSignature, SemanticObject};
use crate::pcg::primitive::PrimitiveId;
use p::dimension_acquisition;

fn traversal(option: bool, two: bool, recursive: bool) -> PrivateCallableMaterializedV5CandidateV1 {
    traversal_full(option, two, recursive, false, false)
}
fn traversal_full(
    option: bool,
    two: bool,
    recursive: bool,
    nested: bool,
    wrapper: bool,
) -> PrivateCallableMaterializedV5CandidateV1 {
    let (module, ordinals) = traversal_source(option, two, recursive, nested, wrapper);
    fixture(module, ordinals)
}
fn traversal_source(
    option: bool,
    two: bool,
    recursive: bool,
    nested: bool,
    wrapper: bool,
) -> (MonoCatModule, Vec<(DefId, u32)>) {
    let (mut module, owner, helpers) = if two {
        let (m, o, hs) = opposite_candidate_order_fixture();
        (m, o, hs.to_vec())
    } else {
        let (m, o, h) = static_reference_origin_fixture();
        (m, o, vec![h])
    };
    for (_, node) in module.graph.nodes.iter_mut() {
        if let MonoCatNode::CatPrimitive { primitive, .. } = node {
            if option && *primitive == PrimitiveId::VectorMap {
                *primitive = PrimitiveId::OptionMap;
            }
        }
    }
    for (i, &helper) in helpers.iter().enumerate() {
        let root = module.definitions[helper].root;
        module.graph.nodes[root] = MonoCatNode::CatPrimitive {
            primitive: if i == 0 {
                PrimitiveId::I64NegChecked
            } else {
                PrimitiveId::I64NegWrapping
            },
            arity: 1,
        };
        if recursive {
            let protocol = module.callable_signatures.by_definition[helper].unwrap();
            let semantic = module
                .callable_signatures
                .semantic(protocol)
                .unwrap()
                .clone();
            let args = module
                .graph
                .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            module.node_semantic_signatures[args] = Some(SemanticMorphismSignature {
                source: semantic.domain,
                target: semantic.domain,
            });
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: semantic.domain,
                target: semantic.codomain,
            });
            module.graph.nodes[root] = MonoCatNode::CatApplyStatic {
                callee: owner,
                args,
            };
            module.graph.application_argument_counts[root] = Some(1);
        }
    }
    let original_root = module.definitions[owner].root;
    let MonoCatNode::CatCompose { inner, .. } = module.graph.nodes[original_root] else {
        panic!()
    };
    let MonoCatNode::CatFanout {
        right: argument, ..
    } = module.graph.nodes[inner]
    else {
        panic!()
    };
    module.graph.nodes[argument] = MonoCatNode::CatPrimitive {
        primitive: PrimitiveId::I64NegChecked,
        arity: 1,
    };
    let protocol = module.callable_signatures.by_definition[owner].unwrap();
    let semantic = module
        .callable_signatures
        .semantic(protocol)
        .unwrap()
        .clone();
    if nested {
        let domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                semantic.domain,
                semantic.domain
            ]));
        let mut owner_signature = semantic.clone();
        owner_signature.domain = domain;
        let owner_protocol = module.callable_signatures.declare(owner_signature);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        let sum =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    semantic.codomain,
                    semantic.domain
                ]));
        module.node_semantic_signatures[original_root] = Some(SemanticMorphismSignature {
            source: semantic.domain,
            target: semantic.codomain,
        });
        let state = module
            .graph
            .add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        module.node_semantic_signatures[state] = Some(SemanticMorphismSignature {
            source: domain,
            target: semantic.domain,
        });
        let body = module.graph.add_node(
            MonoCatNode::CatCompose {
                inner: state,
                outer: original_root,
            },
            SourceAnchor::Synthetic,
        );
        module.node_semantic_signatures[body] = Some(SemanticMorphismSignature {
            source: domain,
            target: semantic.codomain,
        });
        let injection = module
            .graph
            .add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        module.node_semantic_signatures[injection] = Some(SemanticMorphismSignature {
            source: semantic.codomain,
            target: sum,
        });
        let step = module.graph.add_node(
            MonoCatNode::CatCompose {
                inner: body,
                outer: injection,
            },
            SourceAnchor::Synthetic,
        );
        module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: domain,
            target: sum,
        });
        let root = module.graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 1,
            },
            SourceAnchor::Synthetic,
        );
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: domain,
            target: semantic.codomain,
        });
        module.definitions[owner].root = root;
    }
    module.callable_topology = None;
    let mut ordinals = if two {
        vec![(helpers[0], 2), (helpers[1], 1), (owner, 3)]
    } else {
        vec![(helpers[0], 1), (owner, 2)]
    };
    if wrapper {
        let args = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: owner,
                args,
            },
            SourceAnchor::Synthetic,
        );
        module.graph.application_argument_counts[root] = Some(1);
        module.node_semantic_signatures[args] = Some(SemanticMorphismSignature {
            source: semantic.domain,
            target: semantic.domain,
        });
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: semantic.domain,
            target: semantic.codomain,
        });
        let mut definition = module.definitions[owner].clone();
        definition.name = "endpoint.acyclic.wrapper".into();
        definition.root = root;
        let id = module.definitions.push(definition);
        module.callable_signatures.by_definition[id] = Some(protocol);
        module.callable_signatures.outputs_by_definition[id] = Some(semantic.codomain);
        ordinals.push((id, 10));
    }
    (module, ordinals)
}
fn iteration_with_capture(capture: bool) -> PrivateCallableMaterializedV5CandidateV1 {
    let (mut module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
    let owner = ordinals[1].0;
    let step = module.definitions[owner].root;
    let sig = module.node_semantic_signatures[step].unwrap();
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec::smallvec![
            sig.target, sig.source
        ]));
    let mut domain = sig.source;
    if capture {
        domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                sig.source, sig.source
            ]));
        let projection = module
            .graph
            .add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let injection = module
            .graph
            .add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        module.node_semantic_signatures[projection] = Some(SemanticMorphismSignature {
            source: domain,
            target: sig.source,
        });
        module.node_semantic_signatures[injection] = Some(SemanticMorphismSignature {
            source: sig.source,
            target: sum,
        });
        module.graph.nodes[step] = MonoCatNode::CatCompose {
            outer: injection,
            inner: projection,
        };
        let old = module.callable_signatures.by_definition[owner].unwrap();
        let mut semantic = module.callable_signatures.semantic(old).unwrap().clone();
        semantic.domain = domain;
        let protocol = module.callable_signatures.declare(semantic);
        module.callable_signatures.by_definition[owner] = Some(protocol);
    } else {
        module.graph.nodes[step] = MonoCatNode::CatInl;
    }
    module.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
        source: domain,
        target: sum,
    });
    let root = module.graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: u16::from(capture),
        },
        SourceAnchor::Synthetic,
    );
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: domain,
        target: sig.target,
    });
    module.definitions[owner].root = root;
    module.callable_topology = None;
    fixture(module, ordinals)
}
fn iteration() -> PrivateCallableMaterializedV5CandidateV1 {
    iteration_with_capture(false)
}

#[test]
fn i3b_ea3e_connected_controls_preserve_complete_d_semantics() {
    stack512(|| {
        for (label, candidate) in [
            ("option", traversal(true, false, false)),
            ("vector", traversal(false, false, false)),
            ("iterate", iteration()),
            ("iterate-capture", iteration_with_capture(true)),
            ("recursive-callback", traversal(false, false, true)),
        ] {
            let custody = Custody::take(&candidate);
            let d = resolve(candidate);
            let before = d.accounting();
            let endpoint = d.refine().unwrap();
            let scope = endpoint
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap();
            identity_gate(
                &scope.independent(),
                &endpoint.predecessor,
                &endpoint.overlay,
            )
            .unwrap();
            assert!(endpoint.accounting().combined > before.combined);
            let controls: usize = endpoint
                .overlay
                .definitions
                .iter()
                .flat_map(|d| d.rows.iter())
                .map(|r| usize::from(!r.outcomes.is_empty()))
                .sum();
            assert_eq!(controls, 1);
            let rows: usize = endpoint
                .overlay
                .definitions
                .iter()
                .map(|d| d.rows.len())
                .sum();
            let outcomes: usize = endpoint
                .overlay
                .definitions
                .iter()
                .flat_map(|d| d.rows.iter())
                .map(|r| r.outcomes.len())
                .sum();
            let r = &endpoint.overlay.readiness.populations;
            assert_eq!(r[0], endpoint.overlay.definitions.len());
            assert_eq!(r[1], controls);
            assert_eq!(r[2], rows + outcomes);
            assert_eq!(r[3], rows + outcomes);
            assert_eq!(
                r[4],
                outcomes
                    + endpoint
                        .overlay
                        .definitions
                        .iter()
                        .map(|d| 1 + d.ordered_failures.len() + usize::from(d.unknown_outcome))
                        .sum::<usize>()
            );
            assert_eq!(r[5], r[0]);
            assert_eq!(r[6], r[0]);
            assert_eq!(&r[7..], &[0; 9]);
            assert!(endpoint.overlay.construction_work > 0);
            assert!(endpoint.independent_construction_work > 0);
            assert!(endpoint.independent_construction_work <= rules::limit(R::AggregateWork));
            for def in endpoint.overlay.definitions.iter() {
                for row in def.rows.iter() {
                    assert!(
                        row.outcomes
                            .iter()
                            .all(|o| o.fact.may_continue
                                == rules::normal_control_continuation(o.tag))
                    );
                }
            }
            println!("EI58 {label}: {:?}", endpoint.accounting());
            custody.check(
                &endpoint
                    .into_resolved()
                    .into_ea2()
                    .into_preparation()
                    .into_inputs()
                    .into_predecessor()
                    .candidate,
            );
        }
    });
}

#[test]
fn i3b_ea3e_vector_exact_once_and_binding_is_per_dynamic_entry() {
    stack512(|| {
        let endpoint = resolve(traversal(false, false, false)).refine().unwrap();
        let p = &endpoint.predecessor;
        let mut found = 0;
        for (d, def) in p.predecessor.definitions.iter().enumerate() {
            for (r, _) in def.records.iter().enumerate() {
                let row = get_row(&p.product, d, r).unwrap();
                if let Some(control::Equation::Vector { binding, rule }) = &row.control {
                    found += 1;
                    assert_eq!(*binding,crate::compiler::effect_preparation::effect_control::projection::BindingScope::PerDynamicTraversalEntry);
                    assert_eq!(rule.allocation_attempts, 1);
                    assert_eq!(rule.allocation_failure_cases, 1);
                    assert_eq!(rule.status_partial_contributions, 1);
                    assert_eq!(row.targets.len(), 1);
                    use crate::compiler::effect_audit::{
                        ResourceObservation as O, ResourceObservationExpr as X,
                    };
                    let mut todo = vec![&row.value.summary.resources];
                    let mut allocations = 0;
                    while let Some(x) = todo.pop() {
                        match x {
                            X::Observe(O::VectorDestinationAllocationAttempt) => allocations += 1,
                            X::Seq(xs) | X::Choice(xs) => todo.extend(xs.iter()),
                            X::Repeat(x) | X::RecursiveScc { body: x, .. } => todo.push(x),
                            _ => (),
                        }
                    }
                    assert_eq!(allocations, 1);
                    assert_eq!(rule.recoverable_publication, None);
                    assert_eq!(rule.nonreturn_rollback, None);
                    assert_eq!(rule.nonreturn_publication, None);
                    assert_eq!(
                        endpoint.overlay.definitions[d].rows[r]
                            .outcomes
                            .iter()
                            .map(|o| o.tag)
                            .collect::<Vec<_>>(),
                        [3, 4, 5, 6, 7, 8]
                    );
                }
            }
        }
        assert_eq!(found, 1);
    });
}

#[test]
fn i3b_ea3e_distinct_candidate_owners_retain_preexisting_protocol_hold() {
    stack512(|| {
        let (module, ordinals) = traversal_source(false, true, false, false, false);
        let session = p::PrivateI2paConstructionSessionV1::fixture(
            dimension_acquisition::typed_preserving_original(module),
            ordinals.into_iter().collect(),
            p::I2paLimitsV1::default(),
            None,
        );
        let p::PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("distinct owner-bound parameter profiles must not be silently identified")
        };
        assert_eq!(failure.stage, p::I2paFailureStageV1::EligibilityValidation);
        assert_eq!(failure.error, p::I2paErrorV1::BlockedSource);
        let blocked = failure.blocked.unwrap();
        blocked.identity.validate().unwrap();
        assert_eq!(blocked.blockers.len(), 1);
        assert!(matches!(
            blocked.blockers[0],
            p::CallableTopologyBlockerV1::ClosedUseNoCommonProtocol { .. }
        ));
        assert_eq!(blocked.core.candidate_edges.len(), 2);
        assert!(blocked.core.open_dependencies.is_empty());
    });
}

#[test]
fn i3b_ea3e_two_callback_binding_component_control_is_not_p_admission() {
    stack512(|| {
        use crate::compiler::effect_preparation::effect_control::{
            ResolvedControlKind, projection,
        };
        let checked = resolve(traversal(false, false, false)).refine().unwrap();
        let (mut module, ordinals) = traversal_source(false, false, false, false, false);
        for (_, node) in module.graph.nodes.iter_mut() {
            if let MonoCatNode::CatPrimitive { primitive, .. } = node {
                if *primitive == PrimitiveId::I64NegChecked {
                    *primitive = PrimitiveId::I64NegWrapping;
                }
            }
        }
        let wrapping = resolve(fixture(module, ordinals)).refine().unwrap();
        let callback = |e: &Endpoint| {
            e.overlay
                .definitions
                .iter()
                .find(|d| d.rows.len() == 1)
                .unwrap()
                .rows[0]
                .value
                .summary
                .clone()
        };
        let callbacks = [callback(&checked), callback(&wrapping)];
        assert_ne!(callbacks[0], callbacks[1]);
        let joined = projection::join(callbacks.iter());
        let projected = projection::project(ResolvedControlKind::VectorMap, &joined);
        assert_eq!(projected.failure.totality, Totality::StatusPartial);
        // Finite equation interpretation only: select once for each entry,
        // repeat that selection, then reselect on a later entry. This does not
        // manufacture an owning two-candidate P or endpoint result.
        let traces: Vec<_> = callbacks.iter().map(|c| [c, c]).collect();
        assert!(traces.iter().all(|t| t[0] == t[1]));
        assert_ne!(traces[0], traces[1]);
        let reentries = [traces[0], traces[1]];
        assert_ne!(reentries[0][0], reentries[1][0]);
    });
}

#[test]
fn i3b_ea3e_recursive_callback_keeps_member_and_control_requirements() {
    stack512(|| {
        let endpoint = resolve(traversal_full(false, false, true, false, true))
            .refine()
            .unwrap();
        for d in endpoint.overlay.definitions.iter() {
            let root = &d.rows[0].value;
            assert!(!root.entries.is_empty());
            assert!(!root.controls.is_empty());
            assert_eq!(root.summary.failure.totality, Totality::GeneralRecursive);
        }
    });
}

#[test]
fn i3b_ea3e_nested_control_keeps_input_evaluation_and_unknown_continuation() {
    stack512(|| {
        let endpoint = resolve(traversal_full(false, false, false, true, false))
            .refine()
            .unwrap();
        let mut controls = 0;
        for (d, def) in endpoint
            .predecessor
            .predecessor
            .definitions
            .iter()
            .enumerate()
        {
            for (r, record) in def.records.iter().enumerate() {
                let row = get_row(&endpoint.predecessor.product, d, r).unwrap();
                if row.control.is_some() {
                    controls += 1;
                    assert!(endpoint.overlay.definitions[d].rows[r].fact.may_continue);
                }
                if matches!(record.kind, plan::Kind::Iterate { .. }) {
                    assert_eq!(row.value.controls.len(), 2);
                    assert_eq!(
                        row.value.summary.failure.totality,
                        Totality::GeneralRecursive
                    );
                    assert_eq!(endpoint.overlay.definitions[d].may_fail.bits & 1, 1);
                }
            }
        }
        assert_eq!(controls, 2);
        let option = resolve(traversal(true, false, true)).refine().unwrap();
        for (d, def) in option
            .predecessor
            .predecessor
            .definitions
            .iter()
            .enumerate()
        {
            for (r, _) in def.records.iter().enumerate() {
                let row = get_row(&option.predecessor.product, d, r).unwrap();
                if let Some(control::Equation::Option {
                    some_invocations, ..
                }) = &row.control
                {
                    assert_eq!(*some_invocations, 1);
                    assert!(option.overlay.definitions[d].rows[r].fact.may_continue);
                    let OrderedFailureExpr::Choice(arms) =
                        &row.value.summary.failure.ordered_failures
                    else {
                        panic!()
                    };
                    assert_eq!(arms[0], OrderedFailureExpr::Empty);
                    assert!(matches!(
                        option.overlay.definitions[d].rows[0]
                            .value
                            .summary
                            .failure
                            .ordered_failures,
                        OrderedFailureExpr::Seq(_)
                    ));
                }
            }
        }
    });
}

#[test]
fn i3b_ea3e_failure_outcome_limit_precedes_variable_storage() {
    let expr = OrderedFailureExpr::PrioritizedCases(
        vec![RecoverableFailureIdentity::IntegerOverflow; 256].into(),
    );
    for available in [257, 256] {
        let s = Scope::new(Limits::default()).unwrap();
        let mut meter = Meter::new();
        meter.counts[R::EndpointOutcomeConstruction as usize] =
            rules::limit(R::EndpointOutcomeConstruction) - available;
        let result = failures(&s, &expr, &mut meter);
        if available == 257 {
            assert_eq!(result.unwrap().len(), 256);
        } else {
            assert!(matches!(
                result,
                Err(Error::EndpointLimit {
                    resource: R::EndpointOutcomeConstruction,
                    ..
                })
            ));
            assert_eq!(s.snapshot().live, METER_PAYLOAD);
        }
    }
    let tree = OrderedFailureExpr::Seq(
        vec![
            OrderedFailureExpr::PrioritizedCases(
                vec![RecoverableFailureIdentity::IntegerOverflow; 3].into(),
            ),
            OrderedFailureExpr::Repeat(Box::new(OrderedFailureExpr::Case(
                RecoverableFailureIdentity::InvalidBounds,
            ))),
        ]
        .into(),
    );
    for available in [8, 7] {
        let s = Scope::new(Limits::default()).unwrap();
        let mut meter = Meter::new();
        meter.counts[R::EndpointOutcomeConstruction as usize] =
            rules::limit(R::EndpointOutcomeConstruction) - available;
        let result = failures(&s, &tree, &mut meter);
        assert_eq!(result.is_ok(), available == 8);
    }
}

#[test]
fn i3b_ea3e_iterate_work_limit_precedes_product_frames() {
    stack512(|| {
        let d = resolve(iteration_with_capture(true));
        let ea2 = &d.predecessor;
        let (definition, row) = ea2
            .definitions
            .iter()
            .enumerate()
            .find_map(|(d, def)| {
                def.records
                    .iter()
                    .position(|r| matches!(r.kind, plan::Kind::Iterate { .. }))
                    .map(|r| (d, r))
            })
            .unwrap();
        let coordinate = control::Coordinate { definition, row };
        for limit in [4, 3] {
            let s = Scope::new(Limits::default()).unwrap();
            let mut meter =
                control::Meter::with_limit(control::Resource::IterateReconstructionWork, limit);
            let result = control::build(&s, ea2, coordinate, &mut meter);
            if limit == 4 {
                assert!(result.unwrap().is_some());
            } else {
                assert_eq!(
                    result.unwrap_err(),
                    Error::ControlLimit {
                        resource: control::Resource::IterateReconstructionWork,
                        limit: 3
                    }
                );
                assert_eq!(s.snapshot().live, METER_PAYLOAD);
            }
        }
    });
}

#[test]
fn i3b_ea3e_scalar_failure_and_shared_occurrences_remain_distinct() {
    stack512(|| {
        for candidate in [
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
        ] {
            let e = resolve(candidate).refine().unwrap();
            assert!(!e.overlay.profile.is_empty());
        }
        let (mut module, ordinals) = many_parallel_direct_fixture(2);
        let caller = ordinals.last().unwrap().0;
        let root = module.definitions[caller].root;
        let MonoCatNode::CatFanout { left, .. } = module.graph.nodes[root] else {
            panic!()
        };
        module.graph.nodes[root] = MonoCatNode::CatFanout { left, right: left };
        module.callable_topology = None;
        let endpoint = resolve(fixture(module, ordinals)).refine().unwrap();
        let d = endpoint
            .predecessor
            .predecessor
            .definitions
            .iter()
            .position(|d| d.definition == caller)
            .unwrap();
        let rows = &endpoint.predecessor.predecessor.definitions[d].records;
        let occurrences: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.node == left)
            .collect();
        assert_eq!(occurrences.len(), 2);
        assert_ne!(
            occurrences[0].1.path.as_ref(),
            occurrences[1].1.path.as_ref()
        );
        assert!(
            occurrences
                .iter()
                .all(|(i, _)| endpoint.overlay.definitions[d].rows[*i].fact.may_execute)
        );
    });
}

#[test]
fn i3b_ea3e_failure_returns_immediate_owner_and_spent_scope() {
    stack512(|| {
        for phase in 0..3 {
            let d = resolve(traversal(false, false, false));
            let bytes = d.identity.bytes.to_vec();
            let before = d.accounting();
            let fail = d
                .refine_checked(|p| {
                    if p == phase {
                        Err(Error::Malformed("injected endpoint"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap_err();
            assert_eq!(fail.error, Error::Malformed("injected endpoint"));
            assert_eq!(fail.predecessor.identity.bytes.as_ref(), bytes);
            assert!(fail.predecessor.accounting().combined > before.combined);
            assert_eq!(fail.predecessor.accounting().live, before.live);
            let spent = fail.predecessor.accounting();
            let e = fail.predecessor.refine().unwrap();
            assert!(e.accounting().combined > spent.combined);
        }
    });
}

#[test]
fn i3b_ea3e_rejects_profile_projection_requirement_and_outcome_tampering() {
    stack512(|| {
        let d = resolve(traversal(false, false, true));
        let s = d.predecessor.resolution_scope.as_ref().unwrap();
        let mut overlay = construct(s, &d, false).unwrap();
        for slot in 0..16 {
            overlay.readiness.populations[slot] += 1;
            assert_eq!(
                identity_gate(s, &d, &overlay).unwrap_err(),
                Error::Malformed("EA-3E readiness populations")
            );
            overlay.readiness.populations[slot] -= 1;
        }
        let work = overlay.construction_work;
        let semantic = identity(s, &d, &overlay).unwrap();
        overlay.construction_work = rules::limit(R::AggregateWork);
        identity_gate(s, &d, &overlay).unwrap();
        let unchanged = identity(s, &d, &overlay).unwrap();
        check::check_identity(s, &semantic, &unchanged).unwrap();
        overlay.construction_work += 1;
        assert!(matches!(
            identity_gate(s, &d, &overlay),
            Err(Error::EndpointLimit {
                resource: R::AggregateWork,
                ..
            })
        ));
        overlay.construction_work = work;
        let saved = overlay.profile[10];
        overlay.profile[10] ^= 1;
        assert!(identity_gate(s, &d, &overlay).is_err());
        overlay.profile[10] = saved;
        let old = overlay.definitions[0].rows[0].value.unknown;
        overlay.definitions[0].rows[0].value.unknown = !old;
        assert!(identity_gate(s, &d, &overlay).is_err());
        overlay.definitions[0].rows[0].value.unknown = old;
        overlay.definitions[0].rows[0].value.controls.truncate(0);
        assert!(identity_gate(s, &d, &overlay).is_err());
        let mut overlay = construct(s, &d, false).unwrap();
        let expected = identity(s, &d, &overlay).unwrap();
        let row = overlay
            .definitions
            .iter_mut()
            .flat_map(|d| d.rows.iter_mut())
            .find(|r| !r.outcomes.is_empty())
            .unwrap();
        row.outcomes[0].normal = !row.outcomes[0].normal;
        let forged = identity(s, &d, &overlay).unwrap();
        assert!(check::check_identity(s, &expected, &forged).is_err());
    });
}
