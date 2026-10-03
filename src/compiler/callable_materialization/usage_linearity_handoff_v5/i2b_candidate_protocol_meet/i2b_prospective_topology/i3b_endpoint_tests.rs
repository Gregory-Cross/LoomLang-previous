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
pub(super) fn traversal_source(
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
pub(super) fn iteration_source(capture: bool) -> (MonoCatModule, Vec<(DefId, u32)>) {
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
    (module, ordinals)
}
fn iteration_with_capture(capture: bool) -> PrivateCallableMaterializedV5CandidateV1 {
    let (module, ordinals) = iteration_source(capture);
    fixture(module, ordinals)
}
pub(super) fn iteration() -> PrivateCallableMaterializedV5CandidateV1 {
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
            let phases = endpoint
                .predecessor
                .predecessor
                .definitions
                .iter()
                .flat_map(|d| d.records.iter())
                .filter(|record| matches!(record.kind, plan::Kind::Call(_)))
                .count();
            assert_eq!(r[2], rows + outcomes + phases);
            assert_eq!(r[3], rows + outcomes + phases);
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

// A finite test consumer. Operational summaries are payloads, never selection
// identities. Candidate coordinates retain both dense arm and exact edge bytes.
fn accepts_vector_entries(
    equation: Option<&control::Equation>,
    candidates: &[(u32, &[u8])],
    entries: &[&[(usize, &OperationalSummary)]],
) -> bool {
    use crate::compiler::effect_preparation::effect_control::projection::{self, BindingScope};
    let Some(control::Equation::Vector {
        binding: BindingScope::PerDynamicTraversalEntry,
        rule,
    }) = equation
    else {
        return false;
    };
    if rule != &projection::VECTOR
        || candidates.len() != 2
        || candidates[0] == candidates[1]
        || entries.is_empty()
    {
        return false;
    }
    entries.iter().all(|entry| {
        let Some(((selected, _), rest)) = entry.split_first() else {
            return false;
        };
        *selected < candidates.len()
            && rest.iter().all(|(next, _)| {
                *next < candidates.len() && candidates[*next] == candidates[*selected]
            })
    })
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
        // Read the checked typed equation. The two-owner source below remains
        // Blocked: combining its actual candidate coordinates with this equation
        // tests only the finite binding rule, not an owning two-candidate route.
        let equations: Vec<_> = checked
            .predecessor
            .product
            .definitions
            .iter()
            .flat_map(|d| d.as_ref().unwrap().rows.iter())
            .filter_map(|r| r.as_ref().unwrap().control.as_ref())
            .filter(|e| matches!(e, control::Equation::Vector { .. }))
            .collect();
        assert_eq!(equations.len(), 1);
        let equation = equations[0];
        let (module, ordinals) = traversal_source(false, true, false, false, false);
        let session = p::PrivateI2paConstructionSessionV1::fixture(
            dimension_acquisition::typed_preserving_original(module),
            ordinals.into_iter().collect(),
            p::I2paLimitsV1::default(),
            None,
        );
        let p::PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("component control must not manufacture P admission")
        };
        assert_eq!(failure.error, p::I2paErrorV1::BlockedSource);
        let blocked = failure.blocked.unwrap();
        assert!(matches!(
            blocked.blockers.as_ref(),
            [p::CallableTopologyBlockerV1::ClosedUseNoCommonProtocol { .. }]
        ));
        let candidates = &blocked.core.candidate_edges;
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].occurrence, candidates[1].occurrence);
        assert_ne!(candidates[0].target_owner, candidates[1].target_owner);
        assert_ne!(candidates[0].ordinal, candidates[1].ordinal);
        assert_ne!(candidates[0].identity, candidates[1].identity);
        let coordinates: Vec<_> = candidates
            .iter()
            .map(|c| (c.ordinal, c.identity.canonical_bytes()))
            .collect();
        let ff = [(0, &callbacks[0]), (0, &callbacks[0])];
        let gg = [(1, &callbacks[1]), (1, &callbacks[1])];
        let fg = [(0, &callbacks[0]), (1, &callbacks[1])];
        assert!(accepts_vector_entries(Some(equation), &coordinates, &[&ff]));
        assert!(accepts_vector_entries(Some(equation), &coordinates, &[&gg]));
        assert!(!accepts_vector_entries(
            Some(equation),
            &coordinates,
            &[&fg]
        ));
        // Each inner slice explicitly represents a new dynamic traversal entry.
        assert!(accepts_vector_entries(
            Some(equation),
            &coordinates,
            &[&ff, &gg]
        ));
        let equal_summaries = [(0, &callbacks[0]), (1, &callbacks[0])];
        assert_eq!(equal_summaries[0].1, equal_summaries[1].1);
        assert!(!accepts_vector_entries(
            Some(equation),
            &coordinates,
            &[&equal_summaries]
        ));
        assert!(!accepts_vector_entries(None, &coordinates, &[&ff]));
        let control::Equation::Vector { binding, rule } = equation else {
            unreachable!()
        };
        let mut changed_rule = *rule;
        changed_rule.allocation_attempts += 1;
        let changed = control::Equation::Vector {
            binding: *binding,
            rule: changed_rule,
        };
        assert!(!accepts_vector_entries(
            Some(&changed),
            &coordinates,
            &[&ff]
        ));
        let replaced = control::Equation::Option {
            binding: projection::BindingScope::PerDynamicTraversalEntry,
            some_invocations: projection::OPTION_SOME_INVOCATIONS,
        };
        assert!(!accepts_vector_entries(
            Some(&replaced),
            &coordinates,
            &[&ff]
        ));
        assert!(!accepts_vector_entries(
            Some(equation),
            &coordinates,
            &[&[(2, &callbacks[0])]]
        ));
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

#[path = "i3b_endpoint_ei58_preservation.rs"]
mod preservation;

fn nested_composition(choice: bool) -> PrivateCallableMaterializedV5CandidateV1 {
    let (mut module, ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
    let owner = ordinals[0].0;
    let old = module.definitions[owner].root;
    let sig = module.node_semantic_signatures[old].clone().unwrap();
    let mut root = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    module.node_semantic_signatures[root] = Some(sig.clone());
    for _ in 0..4 {
        let leaf = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        module.node_semantic_signatures[leaf] = Some(sig.clone());
        root = module.graph.add_node(
            MonoCatNode::CatCompose {
                inner: root,
                outer: leaf,
            },
            SourceAnchor::Synthetic,
        );
        module.node_semantic_signatures[root] = Some(sig.clone());
    }
    if choice {
        let leaf = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        module.node_semantic_signatures[leaf] = Some(sig.clone());
        root = module.graph.add_node(
            MonoCatNode::CatCase {
                left: root,
                right: leaf,
            },
            SourceAnchor::Synthetic,
        );
        let sum =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    sig.source, sig.source
                ]));
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: sum,
            target: sig.target,
        });
        let old_protocol = module.callable_signatures.by_definition[owner].unwrap();
        let mut semantic = module
            .callable_signatures
            .semantic(old_protocol)
            .unwrap()
            .clone();
        semantic.domain = sum;
        let protocol = module.callable_signatures.declare(semantic);
        module.callable_signatures.by_definition[owner] = Some(protocol);
    }
    module.definitions[owner].root = root;
    module.callable_topology = None;
    fixture(module, ordinals)
}

#[test]
fn i3b_ea3e_relation_populations_are_schedule_independent_and_work_is_bounded() {
    stack512(|| {
        let resolved = resolve(nested_composition(false));
        assert_eq!(resolved.predecessor.definitions.len(), 1);
        assert_eq!(resolved.predecessor.definitions[0].records.len(), 9);
        let mut lanes = Vec::new();
        for independent in [false, true] {
            let s = Scope::new(Limits::default()).unwrap();
            let mut meter = Meter::new();
            let overlay = construct_metered(&s, &resolved, independent, &mut meter).unwrap();
            assert_eq!(meter.counts[R::PredecessorEdges as usize], 8);
            assert_eq!(meter.counts[R::SequenceRelations as usize], 4);
            for resource in [
                R::RegionArmRelations,
                R::InvocationRelations,
                R::CallableEquationReferences,
                R::ControlRelations,
                R::GeneratedSupportHyperedges,
                R::PropagationProofWork,
            ] {
                assert_eq!(meter.counts[resource as usize], 0, "{resource:?}");
            }
            let visits = meter.row_visits;
            assert_eq!(visits % 9, 0);
            assert_eq!(
                meter.counts[R::FixedPointQueueOperations as usize],
                (visits / 9) * 21
            );
            assert!(overlay.definitions[0].rows.iter().all(|r| r.fact
                == Fact {
                    may_execute: true,
                    may_continue: true
                }));
            lanes.push((
                meter.counts,
                identity(&s, &resolved, &overlay).unwrap().bytes.to_vec(),
                visits,
            ));
            for resource in [
                R::PredecessorEdges,
                R::SequenceRelations,
                R::FixedPointQueueOperations,
                R::AggregateWork,
            ] {
                let exact = meter.counts[resource as usize];
                for limit in [exact, exact - 1] {
                    let scope = Scope::new(Limits::default()).unwrap();
                    let mut bounded = Meter::with_limit(resource, limit);
                    let result = construct_metered(&scope, &resolved, independent, &mut bounded);
                    if limit == exact {
                        assert!(result.is_ok(), "{resource:?} {independent}");
                    } else {
                        assert_eq!(
                            result.unwrap_err(),
                            Error::EndpointLimit { resource, limit }
                        );
                        assert_eq!(scope.snapshot().live, METER_PAYLOAD);
                        assert!(bounded.counts[R::CoordinateInventory as usize] > 0);
                    }
                }
            }
        }
        assert_eq!(lanes[0].1, lanes[1].1);
        assert_ne!(
            lanes[0].0[R::FixedPointQueueOperations as usize],
            lanes[1].0[R::FixedPointQueueOperations as usize]
        );
        assert_ne!(lanes[0].2, lanes[1].2);
        println!(
            "EI58-R3 nested populations/work: forward={:?}; reverse={:?}",
            lanes[0].0, lanes[1].0
        );
    });
}

#[test]
fn i3b_ea3e_relation_guards_cover_choice_invocation_and_callable_requirements() {
    stack512(|| {
        for (candidate, resources) in [
            (nested_composition(true), vec![R::RegionArmRelations]),
            (nontrivial_chain(), vec![R::InvocationRelations]),
            (
                traversal(false, false, true),
                vec![R::CallableEquationReferences, R::ControlRelations],
            ),
        ] {
            let resolved = resolve(candidate);
            let mut counts = Vec::new();
            for independent in [false, true] {
                let scope = Scope::new(Limits::default()).unwrap();
                let mut meter = Meter::new();
                construct_metered(&scope, &resolved, independent, &mut meter).unwrap();
                counts.push(meter.counts);
                let (rows, work_per_pass) = match resources[0] {
                    R::RegionArmRelations => (11, 27),
                    R::InvocationRelations => (
                        5,
                        9 + resolved
                            .predecessor
                            .definitions
                            .iter()
                            .flat_map(|d| d.records.iter())
                            .filter(|r| matches!(r.kind, plan::Kind::Call(_)))
                            .count(),
                    ),
                    _ => (0, 0),
                };
                if rows != 0 {
                    assert_eq!(meter.row_visits % rows, 0);
                    assert_eq!(
                        meter.counts[R::FixedPointQueueOperations as usize],
                        (meter.row_visits / rows) * work_per_pass
                    );
                }
                assert_eq!(meter.counts[R::PropagationProofWork as usize], 0);
                assert_eq!(meter.counts[R::GeneratedSupportHyperedges as usize], 0);
                for &resource in &resources {
                    let exact = meter.counts[resource as usize];
                    assert!(exact > 0, "{resource:?}");
                    for limit in [exact, exact - 1] {
                        let scope = Scope::new(Limits::default()).unwrap();
                        let result = construct_metered(
                            &scope,
                            &resolved,
                            independent,
                            &mut Meter::with_limit(resource, limit),
                        );
                        if limit == exact {
                            assert!(result.is_ok());
                        } else {
                            assert_eq!(
                                result.unwrap_err(),
                                Error::EndpointLimit { resource, limit }
                            );
                            assert_eq!(scope.snapshot().live, METER_PAYLOAD);
                        }
                    }
                }
            }
            for resource in [
                R::PredecessorEdges,
                R::SequenceRelations,
                R::RegionArmRelations,
                R::InvocationRelations,
                R::CallableEquationReferences,
                R::ControlRelations,
            ] {
                assert_eq!(counts[0][resource as usize], counts[1][resource as usize]);
            }
        }
    });
}

#[test]
fn i3b_ea3e_invocation_phase_preserves_ei58_semantic_projection() {
    stack512(|| {
        for candidate in [
            traversal(true, false, false),
            traversal(false, false, false),
            iteration(),
            iteration_with_capture(true),
            traversal(false, false, true),
            traversal_full(false, false, false, true, false),
            traversal_full(false, false, true, false, true),
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
            nested_composition(false),
            nested_composition(true),
        ] {
            let resolved = resolve(candidate);
            for independent in [false, true] {
                let old_scope = Scope::new(Limits::default()).unwrap();
                let old = preservation::construct_ei58(&old_scope, &resolved, independent).unwrap();
                let new_scope = Scope::new(Limits::default()).unwrap();
                let new = construct(&new_scope, &resolved, independent).unwrap();
                let old_bytes = preservation::identity_ei58(&old_scope, &resolved, &old).unwrap();
                let new_bytes = preservation::identity_ei58(&new_scope, &resolved, &new).unwrap();
                assert_eq!(old_bytes.bytes.as_ref(), new_bytes.bytes.as_ref());
                let phases: usize = new
                    .definitions
                    .iter()
                    .map(|d| d.rows.iter().filter(|r| r.invocation.is_some()).count())
                    .sum();
                let mut expected_readiness = old.readiness;
                expected_readiness.populations[2] += phases;
                expected_readiness.populations[3] += phases;
                assert_eq!(expected_readiness, new.readiness);
                for (old_def, new_def) in old.definitions.iter().zip(new.definitions.iter()) {
                    for (old_row, new_row) in old_def.rows.iter().zip(new_def.rows.iter()) {
                        assert_eq!(old_row.fact, new_row.fact);
                        assert_eq!(old_row.outcomes.as_ref(), new_row.outcomes.as_ref());
                        assert_eq!(old_row.value.summary, new_row.value.summary);
                        assert_eq!(
                            old_row.value.entries.as_ref(),
                            new_row.value.entries.as_ref()
                        );
                        assert_eq!(
                            old_row.value.controls.as_ref(),
                            new_row.value.controls.as_ref()
                        );
                    }
                }
            }
        }
    });
}

// Draft insertion in i3b_endpoint_tests.rs after the existing two-callback
// component-control test. The only future API assumed is
// SelectedProfile::with_invocation_v2(), as specified by the primary.
// Keep the old Baseline rejection test: this exercises the separately selected
// C V2 successor and must not broaden Baseline admission.
#[test]
fn i2b_c_v2_genuine_two_owner_owning_endpoint_and_binding() {
    fn selected(
        module: MonoCatModule,
        ordinals: Vec<(DefId, u32)>,
    ) -> PrivateCallableMaterializedV5CandidateV1 {
        let mut session = p::PrivateI2paConstructionSessionV1::fixture(
            dimension_acquisition::typed_preserving_original(module),
            ordinals.into_iter().collect(),
            p::I2paLimitsV1::default(),
            None,
        );
        session.derivation_profile = session.derivation_profile.with_invocation_v2();
        // The existing I3A test helper commits only Prepared P authority and
        // panics with P's stage/error on rejection.
        super::super::super::super::super::tests::commit(session)
    }

    stack512(|| {
        // Ordinary direct invocation goes through the same selected P -> I3A
        // -> EA-2 -> EA-3 -> endpoint ownership chain.
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let ordinary = selected(module, ordinals);
        let ordinary_custody = Custody::take(&ordinary);
        let ordinary_endpoint = resolve(ordinary).refine().unwrap();
        assert!(!ordinary_endpoint.overlay.definitions.is_empty());
        ordinary_custody.check(
            &ordinary_endpoint
                .into_resolved()
                .into_ea2()
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );

        for (label, option) in [("option", true), ("vector", false)] {
            let (module, ordinals) = traversal_source(option, true, false, false, false);
            let candidate = selected(module, ordinals);
            let edges = &candidate.callable_source.core.candidate_edges;
            assert_eq!(edges.len(), 2, "{label}: two retained candidate edges");
            assert_eq!(edges[0].occurrence, edges[1].occurrence);
            assert_ne!(edges[0].target_owner, edges[1].target_owner);
            assert_ne!(edges[0].ordinal, edges[1].ordinal);
            assert_ne!(edges[0].identity, edges[1].identity);
            // Copy only the already accepted exact coordinates before moving
            // the owning candidate into I3. No synthetic candidate is made.
            let coordinates: Vec<_> = edges
                .iter()
                .map(|edge| {
                    (
                        edge.ordinal,
                        edge.identity.canonical_bytes().to_vec(),
                        edge.target_owner.canonical_bytes().to_vec(),
                    )
                })
                .collect();
            let custody = Custody::take(&candidate);
            let endpoint = resolve(candidate).refine().unwrap();
            {
                let equations: Vec<_> = endpoint
                    .predecessor
                    .product
                    .definitions
                    .iter()
                    .flat_map(|definition| definition.as_ref().unwrap().rows.iter())
                    .filter_map(|row| row.as_ref().unwrap().control.as_ref())
                    .collect();
                assert_eq!(equations.len(), 1, "{label}: one actual control");
                let equation = equations[0];
                // EA-2 sorts definitions by canonical owner bytes. Match the
                // retained candidate target identity, never a local DefId or
                // a guessed definition position.
                let summaries: Vec<OperationalSummary> = coordinates
                    .iter()
                    .map(|(_, _, owner)| {
                        let definitions: Vec<_> = endpoint
                            .predecessor
                            .predecessor
                            .definitions
                            .iter()
                            .enumerate()
                            .filter(|(_, definition)| &*definition.owner == owner.as_slice())
                            .collect();
                        assert_eq!(definitions.len(), 1);
                        let (index, definition) = definitions[0];
                        assert_eq!(definition.records.len(), 1);
                        endpoint.overlay.definitions[index].rows[0]
                            .value
                            .summary
                            .clone()
                    })
                    .collect();
                assert_ne!(summaries[0], summaries[1]);
                if option {
                    let control::Equation::Option {
                        binding,
                        some_invocations,
                    } = equation
                    else {
                        panic!("{label}: expected Option control")
                    };
                    assert_eq!(
                        *binding,
                        crate::compiler::effect_preparation::effect_control::projection::BindingScope::PerDynamicTraversalEntry
                    );
                    assert_eq!(*some_invocations, 1);
                } else {
                    let exact: Vec<(u32, &[u8])> = coordinates
                        .iter()
                        .map(|(ordinal, edge, _)| (*ordinal, edge.as_slice()))
                        .collect();
                    let first = [(0, &summaries[0]), (0, &summaries[0])];
                    let second = [(1, &summaries[1]), (1, &summaries[1])];
                    let mixed = [(0, &summaries[0]), (1, &summaries[1])];
                    assert!(accepts_vector_entries(Some(equation), &exact, &[&first]));
                    assert!(accepts_vector_entries(Some(equation), &exact, &[&second]));
                    assert!(accepts_vector_entries(
                        Some(equation),
                        &exact,
                        &[&first, &second]
                    ));
                    assert!(!accepts_vector_entries(Some(equation), &exact, &[&mixed]));
                    let equal_payloads = [(0, &summaries[0]), (1, &summaries[0])];
                    assert_eq!(equal_payloads[0].1, equal_payloads[1].1);
                    assert!(!accepts_vector_entries(
                        Some(equation),
                        &exact,
                        &[&equal_payloads]
                    ));
                }
            }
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
fn i2b_c_v2_entry_mode_and_rule_are_independent_in_the_owning_chain() {
    stack512(|| {
        let (module, ordinals) = traversal_source(false, true, false, false, false);
        let mut session = p::PrivateI2paConstructionSessionV1::fixture(
            dimension_acquisition::typed_preserving_original(module),
            ordinals.into_iter().collect(),
            p::I2paLimitsV1::default(),
            None,
        );
        session.derivation_profile =
            dimension_acquisition::complete::SelectedProfile::entry().with_invocation_v2();
        let candidate = super::super::super::super::super::tests::commit(session);
        assert_eq!(candidate.callable_source.core.candidate_edges.len(), 2);
        let custody = Custody::take(&candidate);
        let endpoint = resolve(candidate).refine().unwrap();
        custody.check(
            &endpoint
                .into_resolved()
                .into_ea2()
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );
    });
}

#[test]
fn i2b_c_v2_accounting_owning_output_limit_preserves_source_and_spent_account() {
    use std::cell::RefCell;
    use std::rc::Rc;
    stack512(|| {
        let (module, ordinals) = traversal_source(false, true, false, false, false);
        let source = dimension_acquisition::typed_preserving_original(module);
        let make_session = |limits| {
            let mut session = p::PrivateI2paConstructionSessionV1::fixture(
                source.clone(),
                ordinals.iter().copied().collect(),
                limits,
                None,
            );
            session.derivation_profile = session.derivation_profile.with_invocation_v2();
            session
        };
        let mut accepted = make_session(p::I2paLimitsV1::default());
        let terminal = Rc::new(RefCell::new(None));
        accepted.terminal = Some(Rc::clone(&terminal));
        let p::PrivateI2paPrepareResultV1::Prepared(prepared) = accepted.prepare() else {
            panic!("genuine two-owner V2 fixture must prepare with unchanged defaults")
        };
        let counters = terminal.borrow().unwrap();
        assert_eq!(prepared.adjuncts.readiness.counters, counters);
        assert_eq!(
            prepared
                .adjuncts
                .readiness
                .identity
                .canonical_bytes()
                .strip_prefix(p::StablePrivateI2paReadinessIdentityV1::DOMAIN)
                .expect("readiness identity retains its exact domain"),
            p::independently_encode_readiness_v1(counters)
                .unwrap()
                .as_ref(),
        );
        println!("C_V2_CORRECTED_P_COUNTERS {counters:?}");
        let candidate = p::commit_private_candidate(prepared);
        assert_eq!(candidate.callable_source.core.candidate_edges.len(), 2);
        let custody = Custody::take(&candidate);
        let endpoint = resolve(candidate).refine().unwrap();
        custody.check(
            &endpoint
                .into_resolved()
                .into_ea2()
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );

        // This finite owning-route limit discriminator is separate from the
        // independent operation-census tests. It does not prove event coverage.
        let limit = counters.canonical_output_bytes.checked_sub(1).unwrap();
        let mut limits = p::I2paLimitsV1::default();
        limits.canonical_output_bytes = limit;
        let mut denied = make_session(limits);
        let spent = Rc::new(RefCell::new(None));
        denied.terminal = Some(Rc::clone(&spent));
        let p::PrivateI2paPrepareResultV1::Rejected(failure) = denied.prepare() else {
            panic!("one-short output budget cannot issue Prepared authority")
        };
        assert_eq!(
            failure.error,
            p::I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A canonical output bytes",
                limit,
            }
        );
        assert!(failure.blocked.is_none());
        assert!(p::semantic_authority_preserved_for_test(
            &source,
            &failure.source
        ));
        assert!(failure.source.module().callable_topology.is_none());
        let spent = spent.borrow().unwrap();
        assert!(spent.canonical_output_bytes > 0);
        assert!(spent.canonical_output_bytes <= limit);
        assert!(spent.source_canonical_bytes > 0 && spent.aggregate_work > 0);
        println!(
            "C_V2_OUTPUT_DENIAL stage={:?} limit={limit} spent={spent:?}",
            failure.stage
        );
    });
}

#[path = "i3b_invocation_phase_tests.rs"]
mod invocation_phase_tests;

#[test]
fn i3b_ea3d_fpre_iterate_capture_kind_separates_encoding_and_reconstruction() {
    use crate::compiler::semantic_signature::IterateCaptureKind;
    stack512(|| {
        let candidate = iteration_with_capture(true);
        let custody = Custody::take(&candidate);
        let d = resolve(candidate);
        let mut iterate = Vec::new();
        for (definition, def) in d.product.definitions.iter().enumerate() {
            for (row, r) in def.as_ref().unwrap().rows.iter().enumerate() {
                if let Some(control::Equation::Iterate { .. }) = &r.as_ref().unwrap().control {
                    iterate.push(control::Coordinate { definition, row });
                }
            }
        }
        assert_eq!(iterate.len(), 1);
        let coordinate = iterate[0];
        let ea2 = &d.predecessor;
        assert!(matches!(
            ea2.definitions[coordinate.definition].records[coordinate.row].kind,
            plan::Kind::Iterate { .. }
        ));
        let s = ea2.resolution_scope.as_ref().unwrap();
        let original = &get_row(&d.product, coordinate.definition, coordinate.row)
            .unwrap()
            .control;
        let Some(control::Equation::Iterate {
            step,
            capture_count,
            capture_kind,
            components,
            result,
            state,
        }) = original
        else {
            panic!("the capturing fixture must retain its checked Iterate equation")
        };
        assert_eq!(*capture_kind, IterateCaptureKind::SourceProduct);
        assert_eq!(*capture_count, 1);
        let kind = |equation: &Option<control::Equation>| match equation {
            Some(control::Equation::Iterate { capture_kind, .. }) => Some(*capture_kind),
            _ => None,
        };
        let same_except_kind = |equation: &Option<control::Equation>| {
            let Some(control::Equation::Iterate {
                step: other_step,
                capture_count: other_count,
                components: other_components,
                result: other_result,
                state: other_state,
                ..
            }) = equation
            else {
                return false;
            };
            other_step == step
                && other_count == capture_count
                && other_components.as_ref() == components.as_ref()
                && other_result == result
                && other_state == state
        };
        let encode = |equation: &Option<control::Equation>| {
            let mut out = Owned::new(s);
            control::encode(s, ea2, &mut out, coordinate, equation.as_ref().unwrap()).unwrap();
            out
        };
        let live = s.snapshot().live;
        let visible = encode(original);
        control::equal(s, original, original).unwrap();

        // Post-production test-only discriminator mutation: a faithful copy of the
        // retained equation with only its capture kind changed. It is not a second
        // admitted source or a producer-issued hidden authority.
        let mut copied = Owned::with_capacity(s, components.len()).unwrap();
        for id in components.iter() {
            copied.push(*id).unwrap();
        }
        let mut mutated = Some(control::Equation::Iterate {
            step: *step,
            capture_count: *capture_count,
            capture_kind: IterateCaptureKind::HiddenClosureEnvironment,
            components: copied,
            result: *result,
            state: *state,
        });
        assert!(same_except_kind(&mutated));
        let hidden = encode(&mutated);
        assert_eq!(visible.len(), hidden.len());
        let tail = visible.len() - 2;
        assert_eq!(visible[..tail], hidden[..tail]);
        assert_eq!(visible[tail..], [0, 1]);
        assert_eq!(hidden[tail..], [1, 1]);
        assert_ne!(visible[..], hidden[..]);
        for (a, b) in [(original, &mutated), (&mutated, original)] {
            assert_eq!(
                control::equal(s, a, b),
                Err(Error::Malformed("EA-3D equation reconstruction"))
            );
        }

        if let Some(control::Equation::Iterate { capture_kind, .. }) = &mut mutated {
            *capture_kind = IterateCaptureKind::SourceProduct;
        }
        assert_eq!(kind(&mutated), Some(IterateCaptureKind::SourceProduct));
        assert!(same_except_kind(&mutated));
        let restored = encode(&mutated);
        assert_eq!(restored[..], visible[..]);
        control::equal(s, original, &mutated).unwrap();
        control::equal(s, &mutated, original).unwrap();
        drop((visible, hidden, restored, mutated));
        assert_eq!(s.snapshot().live, live);
        custody.check(
            &d.into_ea2()
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );
    });
}
