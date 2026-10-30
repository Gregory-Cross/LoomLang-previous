use super::super::super::super::super::super::super::super::tests::{
    Custody, commit, fixture, stack512, textual,
};
use super::super::super::super::tests::{nontrivial_chain, resolve};
use super::super::super::tests::{iteration, traversal_source};
use super::*;

pub(super) fn recover(a: super::super::Session) -> PrivateCallableMaterializedV5CandidateV1 {
    a.into_endpoint()
        .into_resolved()
        .into_ea2()
        .into_preparation()
        .into_inputs()
        .into_predecessor()
        .candidate
}
pub(super) fn ready(candidate: PrivateCallableMaterializedV5CandidateV1) -> super::super::Session {
    resolve(candidate)
        .refine()
        .unwrap()
        .begin_finalization()
        .unwrap()
}
pub(super) fn selected_traversal(
    option: bool,
    recursive: bool,
) -> PrivateCallableMaterializedV5CandidateV1 {
    // RC1 R6 (D1): the single-owner traversal; its users test EA-4 routes,
    // not plural Closed callback preparation, which D1 blocks.
    let (module, ordinals) = traversal_source(option, false, recursive, false, false);
    let mut p=PrivateI2paConstructionSessionV1::fixture(
        super::super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module),
        ordinals.into_iter().collect(),I2paLimitsV1::default(),None);
    p.derivation_profile = p.derivation_profile.with_invocation_v2();
    commit(p)
}
#[test]
fn i3c_ea4b_owning_empty_scalar_call_and_control_routes_on_512k_stack() {
    stack512(|| {
        for candidate in [
            fixture(
                MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                vec![],
            ),
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
            selected_traversal(true, false),
            selected_traversal(false, false),
            iteration(),
        ] {
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let prior = a.predecessor.accounting();
            let a_bytes = a.identity.bytes.to_vec();
            let expected_defs = a.predecessor.predecessor.predecessor.definitions.len();
            let b = a.complete_behavior().unwrap();
            assert_eq!(b.completed.definitions.len(), expected_defs);
            assert_eq!(b.predecessor.identity.bytes.as_ref(), a_bytes);
            assert_eq!(
                b.completed.entry_by_source_vertex.len(),
                b.projection.vertex_count()
            );
            for def in b.completed.definitions.iter() {
                let c = &b.completed.components[def.entry.component as usize];
                let member = &c.members[def.entry.ordinal as usize];
                assert_eq!(member.source_vertex, def.source_vertex);
                assert!(!def.behavior_identity.is_empty());
            }
            let a = b.into_finalization();
            assert_eq!(a.predecessor.accounting().live, prior.live);
            assert!(a.predecessor.accounting().combined > prior.combined);
            custody.check(&recover(a));
        }
    });
}
#[test]
fn i3c_ea4b_failures_return_immediate_a_owner_and_retain_spent_work() {
    stack512(|| {
        for stage in [
            0, 1, 2, 3, 4, 10, 11, 12, 13, 14, 15, 16, 20, 21, 22, 30, 31, 32,
        ] {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let before = a.predecessor.accounting();
            let identity = a.identity.bytes.to_vec();
            let f = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |at| {
                        if at == stage {
                            Err(Error::Malformed("injected EA-4-B"))
                        } else {
                            Ok(())
                        }
                    },
                    |_, _| Ok(()),
                )
                .unwrap_err();
            assert_eq!(f.error, Error::Malformed("injected EA-4-B"));
            assert_eq!(f.predecessor.identity.bytes.as_ref(), identity);
            assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
            assert!(f.predecessor.predecessor.accounting().combined > before.combined);
            assert!(f.predecessor.behavior_budget.as_ref().unwrap().work[0] > 0);
            custody.check(&recover(f.predecessor));
        }
    });
}
#[test]
fn i3c_ea4b_scope_window_refuses_before_work_and_keeps_independent_usage() {
    let s = Scope::new(Limits::default()).unwrap();
    let w = s.behavior_window([3, 1]).unwrap();
    s.charge(READ, 2).unwrap();
    let before = s.snapshot();
    assert!(matches!(
        s.charge(WRITE, 2),
        Err(Error::BehaviorLimit {
            resource: BResource::AggregateWork,
            ..
        })
    ));
    assert_eq!(before, s.snapshot());
    s.independent().charge(COMPARE, 1).unwrap();
    assert_eq!(w.finish(), [3, 1]);
    let w = s.behavior_window([9, 0]).unwrap();
    let before = s.snapshot();
    assert!(matches!(
        s.independent().charge(READ, 1),
        Err(Error::BehaviorLimit {
            resource: BResource::ReconstructionWork,
            ..
        })
    ));
    assert_eq!(before, s.snapshot());
    assert_eq!(w.finish(), [0, 0]);
}
#[test]
fn i3c_ea4b_entry_rejects_retained_a_and_endpoint_mutation_before_checkpoint() {
    stack512(|| {
        for kind in 0..4 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let mut a = ready(candidate);
            match kind {
                0 => a.core.calls += 1,
                1 => {
                    let id = &mut a.core.inventory;
                    let n = id.bytes.len() - 1;
                    id.bytes[n] ^= 1;
                    id.digest = stable_digest(id.domain, &id.bytes);
                }
                2 => {
                    a.predecessor.overlay.definitions[0].rows[0]
                        .fact
                        .may_continue ^= true
                }
                _ => a.identity.digest.0[0] ^= 1,
            }
            let before = a.predecessor.accounting();
            let mut reached = false;
            let f = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |_| {
                        reached = true;
                        Ok(())
                    },
                    |_, _| Ok(()),
                )
                .unwrap_err();
            assert!(!reached);
            assert!(matches!(f.error, Error::Malformed(_)));
            assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
            custody.check(&recover(f.predecessor));
        }
    });
}
#[test]
fn i3c_ea4b_independent_check_rejects_complete_record_and_entry_tampering() {
    stack512(|| {
        for kind in 0..6 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let before = a.predecessor.accounting();
            let f = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |_| Ok(()),
                    |_, c| {
                        match kind {
                            0 => c.entry_by_source_vertex[0].ordinal += 1,
                            1 => c.definitions[0].entry.ordinal += 1,
                            2 => {
                                let bytes = &mut c.definitions[0].canonical_summary;
                                let n = bytes.len() - 1;
                                bytes[n] ^= 1;
                            }
                            3 => {
                                let bytes = &mut c.components[0].identity;
                                let n = bytes.len() - 1;
                                bytes[n] ^= 1;
                            }
                            4 => c.components[0].members[0].source_vertex += 1,
                            _ => c.definitions[0].fingerprint.0[0] ^= 1,
                        }
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(
                matches!(f.error, Error::Malformed(_)),
                "{kind}: {:?}",
                f.error
            );
            assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
            custody.check(&recover(f.predecessor));
        }
    });
}
#[test]
fn i3c_ea4b_resource_guards_are_atomic_sticky_and_cannot_be_increased() {
    for r in BResource::ALL {
        let mut limits = Budgets::default();
        limits.limits[r.index()] = 1;
        let scope = Scope::new(Limits::default()).unwrap();
        let mut store = Store {
            scope,
            budget: Budget::new(limits).unwrap(),
        };
        store.charge(r, 1).unwrap();
        let before = store.scope.snapshot();
        let counts = store.budget.counts;
        assert_eq!(
            store.charge(r, 1),
            Err(Error::BehaviorLimit {
                resource: r,
                limit: 1
            })
        );
        assert_eq!(store.scope.snapshot(), before);
        assert_eq!(store.budget.counts, counts);
        let mut too_large = Budgets::default();
        too_large.limits[r.index()] += 1;
        assert_eq!(Budget::new(too_large).unwrap_err(), Error::Policy);
    }
}
#[test]
fn i3c_ea4b_callable_inventory_exact_limit_and_one_short_preserve_predecessor() {
    stack512(|| {
        for short in [false, true] {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            // Independent source census, not an observed emitted usage total.
            let count = a.predecessor.predecessor.predecessor.definitions.len();
            assert!(count > 0);
            let mut limits = Budgets::default();
            limits.limits[BResource::CallableVertices.index()] = count - usize::from(short);
            let before = a.predecessor.accounting();
            let outcome = a.complete_behavior_checked(limits, |_| Ok(()), |_, _| Ok(()));
            let a = if short {
                let f = outcome.unwrap_err();
                assert_eq!(
                    f.error,
                    Error::BehaviorLimit {
                        resource: BResource::CallableVertices,
                        limit: count - 1
                    }
                );
                assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
                f.predecessor
            } else {
                outcome.unwrap().into_finalization()
            };
            custody.check(&recover(a));
        }
    });
}
#[test]
fn i3c_ea4b_budgets_cannot_be_reset_on_retry() {
    stack512(|| {
        let a = ready(nontrivial_chain());
        let mut limits = Budgets::default();
        limits.limits[BResource::CallableVertices.index()] = 0;
        let f = a
            .complete_behavior_checked(limits, |_| Ok(()), |_, _| Ok(()))
            .unwrap_err();
        let work = f.predecessor.predecessor.accounting();
        let retried = f.predecessor.complete_behavior().unwrap_err();
        assert_eq!(retried.error, Error::Policy);
        assert_eq!(retried.predecessor.predecessor.accounting(), work);
        assert_eq!(retried.predecessor.behavior_budget.unwrap().limits, limits);
    });
}

#[test]
fn i3c_ea4b_self_and_mutual_recursion_bind_exact_component_entries() {
    use super::super::super::super::super::super::super::super::super::super::tests::{
        DirectFixtureKind, cyclic_direct_fixture, direct_fixture,
    };
    stack512(|| {
        for count in [1, 3] {
            let (module, ordinals) = if count == 1 {
                direct_fixture(DirectFixtureKind::TailSelf, 0)
            } else {
                cyclic_direct_fixture(count)
            };
            let candidate = fixture(module, ordinals);
            let custody = Custody::take(&candidate);
            let b = ready(candidate).complete_behavior().unwrap();
            assert_eq!(b.completed.components.len(), 1);
            assert_eq!(b.completed.components[0].members.len(), count);
            assert_eq!(b.completed.definitions.len(), count);
            for definition in b.completed.definitions.iter() {
                let v = b.projection.vertex(definition.source_vertex as usize);
                assert!(v.may_failure.known_cases.is_empty());
                assert!(!v.may_failure.contains_unknown);
            }
            for definition in b.predecessor.predecessor.overlay.definitions.iter() {
                assert_eq!(
                    definition.rows[0].value.summary.failure.totality,
                    crate::compiler::effect_audit::Totality::GeneralRecursive
                );
            }
            for member in b.completed.components[0].members.iter() {
                assert_eq!(member.references.len(), 1);
                assert!(matches!(
                    member.references[0].target,
                    kernel::ReferenceTarget::Internal(_)
                ));
            }
            for (i, def) in b.completed.definitions.iter().enumerate() {
                for other in b.completed.definitions.iter().skip(i + 1) {
                    assert_ne!(def.entry.ordinal, other.entry.ordinal);
                    assert_ne!(
                        def.behavior_identity.as_ref(),
                        other.behavior_identity.as_ref()
                    );
                }
            }
            custody.check(&recover(b.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4b_direct_manifests_do_not_accumulate_transitive_dependencies() {
    stack512(|| {
        let b = ready(nontrivial_chain()).complete_behavior().unwrap();
        assert_eq!(b.completed.components.len(), 3);
        assert_eq!(b.projection.edge_count(), 2);
        let mut references = 0;
        for (source, c) in b.completed.components.iter().enumerate() {
            assert_eq!(c.members.len(), 1);
            let member = &c.members[0];
            assert!(member.references.len() <= 1);
            references += member.references.len();
            for reference in member.references.iter() {
                let kernel::ReferenceTarget::External { component, entry } = reference.target
                else {
                    panic!()
                };
                assert!((component as usize) < source);
                assert_eq!(entry, 0);
            }
        }
        assert_eq!(references, 2);
    });
}

#[test]
fn i3c_ea4b_nonsemantic_accounting_changes_do_not_change_completed_behavior() {
    stack512(|| {
        let left = ready(nontrivial_chain()).complete_behavior().unwrap();
        let mut a = ready(nontrivial_chain());
        a.predecessor.overlay.construction_work += 7;
        a.predecessor.independent_construction_work += 11;
        let right = a.complete_behavior().unwrap();
        let s = right
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .independent();
        same_source(&s, &left.projection, &right.projection).unwrap();
        same_completion(&s, &left.completed, &right.completed).unwrap();
        assert_eq!(
            left.predecessor.identity.bytes.as_ref(),
            right.predecessor.identity.bytes.as_ref()
        );
    });
}

#[test]
fn i3c_ea4b_independent_check_covers_retained_routing_and_order_buffers() {
    stack512(|| {
        for kind in 0..3 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let before = a.predecessor.accounting();
            let f = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |_| Ok(()),
                    |p, _| {
                        p.poison_routing(kind);
                        Ok(())
                    },
                )
                .unwrap_err();
            assert_eq!(
                f.error,
                Error::Malformed(if kind == 2 {
                    "EA-4-B retained bytes"
                } else {
                    "EA-4-B retained scalar"
                })
            );
            assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
            custody.check(&recover(f.predecessor));
        }
    });
}

// An independent field enumeration of the one-member, no-edge subject. This
// does not read emitted usage or invoke the kernel's size/encoding helpers.
fn scalar_encoding_amounts(p: &projection::Projection) -> [usize; 3] {
    assert_eq!(p.vertex_count(), 1);
    assert_eq!(p.edge_count(), 0);
    let v = p.vertex(0);
    let frame = |n: usize| 8 + n;
    let schema = frame(b"loom.effect-audit.ea4-b.behavior-schema".len())
        + 2
        + p.profile()
            .schema_parts
            .iter()
            .map(|s| frame(s.len()))
            .sum::<usize>();
    let completeness = match v.completeness {
        kernel::Completeness::ComponentBacked { .. } => 2,
        _ => 1,
    };
    let failure = frame(b"ea4b.may-failure.v1".len()) + 8 + v.may_failure.known_cases.len() + 1;
    let manifest = frame(b"ea4b.direct-manifest.v1".len()) + 2 + 8;
    let member = frame(b"ea4b.completed-member.v1".len())
        + 2
        + 4
        + 1
        + frame(v.coordinate.len())
        + frame(v.refined_summary.len())
        + frame(v.endpoint_outcome.len())
        + completeness
        + failure
        + 8
        + frame(manifest);
    let component = frame(b"loom.effect-audit.ea4-b.completed-component".len())
        + 2
        + frame(schema)
        + 8
        + frame(member)
        + 8;
    let component_identity = frame(b"loom.effect-audit.ea4-b.component-identity".len())
        + 2
        + frame(schema)
        + frame(component);
    let identity = frame(b"loom.effect-audit.ea4-b.behavior-identity".len())
        + 2
        + frame(schema)
        + frame(component_identity)
        + 4
        + frame(v.definition.unwrap().len())
        + frame(v.refined_summary.len())
        + frame(v.endpoint_outcome.len())
        + failure
        + frame(manifest);
    let summary = frame(b"loom.effect-audit.ea4-b.definition-summary".len())
        + 2
        + frame(v.definition.unwrap().len())
        + frame(v.refined_summary.len())
        + frame(v.endpoint_outcome.len())
        + completeness
        + frame(component_identity)
        + 4
        + frame(manifest)
        + failure
        + frame(identity);
    [schema, component, summary]
}
#[test]
fn i3c_ea4b_encoding_limits_use_independent_field_census_and_pre_effect_refusal() {
    stack512(|| {
        for (which, resource, last) in [
            (0, BResource::BehaviorSchemaBytes, 1),
            (
                1,
                BResource::ComponentCanonicalBytes,
                10 + kernel::Stage::ComponentReservation as u8,
            ),
            (
                2,
                BResource::CompletedSummaryCanonicalBytes,
                10 + kernel::Stage::FirstBehaviorIdentity as u8,
            ),
        ] {
            for short in [false, true] {
                let candidate = textual("textual_source_scalar");
                let custody = Custody::take(&candidate);
                let a = ready(candidate);
                let amount = {
                    let scope = a
                        .predecessor
                        .predecessor
                        .predecessor
                        .resolution_scope
                        .as_ref()
                        .unwrap()
                        .clone();
                    let mut store = Store {
                        scope,
                        budget: Budget::new(Budgets::default()).unwrap(),
                    };
                    let p = projection::project(&mut store, &a.predecessor, false).unwrap();
                    scalar_encoding_amounts(&p)[which]
                };
                let before = a.predecessor.accounting();
                let identity = a.identity.bytes.to_vec();
                let mut limits = Budgets::default();
                limits.limits[resource.index()] = amount - usize::from(short);
                let mut reached = None;
                let outcome = a.complete_behavior_checked(
                    limits,
                    |stage| {
                        reached = Some(stage);
                        Ok(())
                    },
                    |_, _| Ok(()),
                );
                let a = if short {
                    let f = outcome.unwrap_err();
                    assert_eq!(
                        f.error,
                        Error::BehaviorLimit {
                            resource,
                            limit: amount - 1
                        }
                    );
                    assert_eq!(reached, Some(last));
                    assert_eq!(f.predecessor.identity.bytes.as_ref(), identity);
                    assert_eq!(f.predecessor.predecessor.accounting().live, before.live);
                    assert!(f.predecessor.predecessor.accounting().combined > before.combined);
                    f.predecessor
                } else {
                    assert_eq!(reached, Some(4));
                    let b = outcome.unwrap();
                    let actual = match which {
                        0 => b.completed.schema.len(),
                        1 => b.completed.components[0].canonical.len(),
                        2 => b.completed.definitions[0].canonical_summary.len(),
                        _ => unreachable!(),
                    };
                    assert_eq!(actual, amount);
                    b.into_finalization()
                };
                custody.check(&recover(a));
            }
        }
    });
}

#[test]
fn i3c_ea4b_entry_work_keeps_a_allowance_and_accumulates_across_retries() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let mut a = ready(candidate);
        let a_work = a.predecessor.finalization_budget.as_ref().unwrap().work;
        let live = a.predecessor.accounting().live;
        let mut prior = 0;
        for _ in 0..2 {
            let failure = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |stage| {
                        if stage == 0 {
                            Err(Error::Malformed("entry retry"))
                        } else {
                            panic!("unexpected behavior work")
                        }
                    },
                    |_, _| Ok(()),
                )
                .unwrap_err();
            assert_eq!(failure.error, Error::Malformed("entry retry"));
            a = failure.predecessor;
            let b = a.behavior_budget.as_ref().unwrap();
            assert!(b.entry_work > prior);
            assert_eq!(b.entry_work, b.work[0]);
            assert_eq!(b.work[1], 0);
            assert_eq!(b.counts, [[0; 17]; 2]);
            assert_eq!(
                a.predecessor.finalization_budget.as_ref().unwrap().work,
                a_work
            );
            assert_eq!(a.predecessor.accounting().live, live);
            prior = b.entry_work;
        }
        let limit = a
            .predecessor
            .finalization_budget
            .as_ref()
            .unwrap()
            .limits
            .limit(Resource::IndependentReconstructionWork);
        a.behavior_budget.as_mut().unwrap().entry_work = limit as u64 - a_work[1];
        let before = a.predecessor.accounting();
        let failure = a
            .complete_behavior_checked(
                Budgets::default(),
                |_| panic!("entry allowance exhausted"),
                |_, _| Ok(()),
            )
            .unwrap_err();
        assert!(matches!(
            failure.error,
            Error::FinalizationLimit {
                resource: Resource::IndependentReconstructionWork,
                ..
            }
        ));
        assert_eq!(failure.predecessor.predecessor.accounting(), before);
        custody.check(&recover(failure.predecessor));
    });
}

pub(super) fn checked_cycle_source(with_caller: bool) -> (MonoCatModule, Vec<(DefId, u32)>) {
    use super::super::super::super::super::super::super::super::super::super::tests::cyclic_direct_fixture;
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::primitive::PrimitiveId;

    let (mut module, mut ordinals) = cyclic_direct_fixture(3);
    let owner = ordinals[0].0;
    let root = module.definitions[owner].root;
    let MonoCatNode::CatApplyStatic { args, .. } = module.graph.nodes[root] else {
        panic!("cycle owner must directly call the next member")
    };
    module.graph.nodes[args] = MonoCatNode::CatPrimitive {
        primitive: PrimitiveId::I64NegChecked,
        arity: 1,
    };
    if with_caller {
        let signature = module.node_semantic_signatures[root].unwrap();
        let argument = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: owner,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        module.graph.application_argument_counts[call] = Some(1);
        module.node_semantic_signatures[argument] = Some(signature);
        module.node_semantic_signatures[call] = Some(signature);
        let mut definition = module.definitions[owner].clone();
        definition.name = "ea4b.acyclic.caller.of.cycle".into();
        definition.root = call;
        let wrapper = module.definitions.push(definition);
        let protocol = module.callable_signatures.by_definition[owner];
        let output = module.callable_signatures.outputs_by_definition[owner];
        module.callable_signatures.by_definition[wrapper] = protocol;
        module.callable_signatures.outputs_by_definition[wrapper] = output;
        ordinals.push((wrapper, 10));
    }
    module.callable_topology = None;
    (module, ordinals)
}

pub(super) fn checked_cycle_with_caller(
    with_caller: bool,
) -> PrivateCallableMaterializedV5CandidateV1 {
    let (module, ordinals) = checked_cycle_source(with_caller);
    fixture(module, ordinals)
}

// The existing traversal_source fixture puts checked negation in the owner and
// its callback. RC1 R6 (D1): the single-owner shape, so its one callback is
// made wrapping. Keep the owner checked-negation.
pub(super) fn traversal_with_wrapping_callbacks(
    option: bool,
) -> PrivateCallableMaterializedV5CandidateV1 {
    use crate::pcg::primitive::PrimitiveId;

    let (mut module, ordinals) = traversal_source(option, false, false, false, false);
    for &(callback, _) in ordinals.iter().take(1) {
        let root = module.definitions[callback].root;
        let MonoCatNode::CatPrimitive { arity, .. } = module.graph.nodes[root] else {
            panic!("nonrecursive callback must be primitive")
        };
        module.graph.nodes[root] = MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegWrapping,
            arity,
        };
    }
    module.callable_topology = None;
    let mut p = PrivateI2paConstructionSessionV1::fixture(
        super::super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module),
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    p.derivation_profile = p.derivation_profile.with_invocation_v2();
    commit(p)
}

#[test]
fn i3c_ea4b_checked_cycle_and_acyclic_caller_retain_complete_failure_closure() {
    use crate::compiler::effect_audit::Totality;

    stack512(|| {
        for with_caller in [false, true] {
            let candidate = checked_cycle_with_caller(with_caller);
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let predecessor_identity = a.identity.bytes.to_vec();
            let summaries: Vec<_> = a
                .predecessor
                .overlay
                .definitions
                .iter()
                .map(|d| d.rows[0].value.summary.clone())
                .collect();
            for summary in summaries.iter() {
                assert_eq!(summary.failure.totality, Totality::GeneralRecursive);
            }
            let b = a.complete_behavior().unwrap();
            assert_eq!(b.predecessor.identity.bytes.as_ref(), predecessor_identity);
            for (before, after) in summaries.iter().zip(
                b.predecessor
                    .predecessor
                    .overlay
                    .definitions
                    .iter()
                    .map(|d| &d.rows[0].value.summary),
            ) {
                assert_eq!(before, after, "ordered predecessor summary changed");
            }
            assert_eq!(b.completed.definitions.len(), 3 + usize::from(with_caller));
            assert_eq!(b.completed.components.len(), 1 + usize::from(with_caller));
            for def in b.completed.definitions.iter() {
                let v = b.projection.vertex(def.source_vertex as usize);
                assert_eq!(v.may_failure.known_cases, &[1]);
                assert!(!v.may_failure.contains_unknown);
            }
            for (i, def) in b.completed.definitions.iter().enumerate() {
                for other in b.completed.definitions.iter().skip(i + 1) {
                    assert_ne!(
                        def.behavior_identity.as_ref(),
                        other.behavior_identity.as_ref()
                    );
                }
            }
            let cycle = b
                .completed
                .components
                .iter()
                .find(|component| component.members.len() == 3)
                .unwrap();
            for (i, member) in cycle.members.iter().enumerate() {
                assert_eq!(member.references.len(), 1);
                assert!(matches!(
                    member.references[0].target,
                    kernel::ReferenceTarget::Internal(_)
                ));
                for other in cycle.members.iter().skip(i + 1) {
                    assert_ne!(member.ordinal, other.ordinal);
                    assert_ne!(member.canonical.as_ref(), other.canonical.as_ref());
                }
            }
            if with_caller {
                let caller = b
                    .completed
                    .components
                    .iter()
                    .find(|component| component.members.len() == 1)
                    .unwrap();
                assert_eq!(caller.members[0].references.len(), 1);
                assert!(matches!(
                    caller.members[0].references[0].target,
                    kernel::ReferenceTarget::External { .. }
                ));
            }
            // Every manifest reference must identify an actual direct outgoing
            // projection edge, even when failure membership is transitive.
            for component in b.completed.components.iter() {
                for member in component.members.iter() {
                    for reference in member.references.iter() {
                        assert_eq!(
                            b.projection.edge(reference.source_edge as usize).source,
                            member.source_vertex as usize
                        );
                    }
                }
            }
            custody.check(&recover(b.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4b_control_failures_follow_occurrence_and_recursive_callback() {
    stack512(|| {
        for option in [true, false] {
            for recursive in [false, true] {
                let candidate = if recursive {
                    selected_traversal(option, true)
                } else {
                    traversal_with_wrapping_callbacks(option)
                };
                let custody = Custody::take(&candidate);
                let a = ready(candidate);
                let summaries: Vec<_> = a
                    .predecessor
                    .overlay
                    .definitions
                    .iter()
                    .map(|d| d.rows[0].value.summary.clone())
                    .collect();
                let b = a.complete_behavior().unwrap();
                for (before, after) in summaries.iter().zip(
                    b.predecessor
                        .predecessor
                        .overlay
                        .definitions
                        .iter()
                        .map(|d| &d.rows[0].value.summary),
                ) {
                    assert_eq!(before, after);
                }
                let controls: Vec<_> = (0..b.projection.vertex_count())
                    .filter(|&i| b.projection.vertex(i).kind == kernel::VertexKind::Control)
                    .collect();
                assert_eq!(controls.len(), 1);
                let control = controls[0];
                let owner = (0..b.projection.edge_count())
                    .map(|i| b.projection.edge(i))
                    .find_map(|edge| {
                        if edge.kind != kernel::EdgeKind::DefinitionToControlOccurrence {
                            return None;
                        }
                        match edge.target {
                            kernel::EdgeTarget::Vertex(target) if target == control => {
                                Some(edge.source)
                            }
                            _ => None,
                        }
                    })
                    .unwrap();
                let expected_owner: &[u8] = if option { &[1] } else { &[1, 4] };
                let expected_control: &[u8] = match (option, recursive) {
                    (true, false) => &[],
                    (false, false) => &[4],
                    (true, true) => &[1],
                    (false, true) => &[1, 4],
                };
                assert_eq!(
                    b.projection.vertex(owner).may_failure.known_cases,
                    expected_owner
                );
                assert_eq!(
                    b.projection.vertex(control).may_failure.known_cases,
                    expected_control
                );
                for i in 0..b.projection.vertex_count() {
                    let vertex = b.projection.vertex(i);
                    assert!(!vertex.may_failure.contains_unknown);
                    if !recursive && i != owner && i != control {
                        assert_eq!(vertex.kind, kernel::VertexKind::Callable);
                        assert!(vertex.may_failure.known_cases.is_empty());
                    }
                }
                for component in b.completed.components.iter() {
                    for member in component.members.iter() {
                        for reference in member.references.iter() {
                            assert_eq!(
                                b.projection.edge(reference.source_edge as usize).source,
                                member.source_vertex as usize
                            );
                        }
                    }
                }
                custody.check(&recover(b.into_finalization()));
            }
        }
    });
}

#[test]
fn i3c_ea4b_independent_failure_closure_rejects_missing_and_unsupported_staged_sets() {
    stack512(|| {
        for mode in 0..4 {
            let candidate = match mode {
                0 => checked_cycle_with_caller(false),
                3 => traversal_with_wrapping_callbacks(false),
                _ => {
                    use super::super::super::super::super::super::super::super::super::super::tests::cyclic_direct_fixture;
                    let (module, ordinals) = cyclic_direct_fixture(3);
                    fixture(module, ordinals)
                }
            };
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let identity = a.identity.bytes.to_vec();
            let scope = a
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let mut reached = false;
            let failure = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |stage| {
                        reached |= stage == 2;
                        Ok(())
                    },
                    |p, c| {
                        let kind = if mode == 3 {
                            kernel::VertexKind::Control
                        } else {
                            kernel::VertexKind::Callable
                        };
                        p.poison_failure(&scope, kind, if mode == 1 { 1 } else { 0 }, mode == 2)?;
                        // Keep both staged Source views and all completed identities
                        // internally consistent. Only a fresh source-derived closure
                        // can expose the omitted/unsupported cyclic contribution.
                        let mut store = Store {
                            scope: scope.clone(),
                            budget: Budget::new(Budgets::default())?,
                        };
                        *c = kernel::complete(p, &mut store).map_err(kernel_error)?;
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(reached);
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "{mode}: {:?}",
                failure.error
            );
            assert_eq!(failure.predecessor.identity.bytes.as_ref(), identity);
            assert_eq!(scope.snapshot().live, before.live);
            assert!(scope.snapshot().combined > before.combined);
            custody.check(&recover(failure.predecessor));
        }
    });
}

#[test]
fn i3c_ea4b_closure_resource_refusal_returns_owner_before_first_dependency_update() {
    stack512(|| {
        for independent in [false, true] {
            // Calibrate only the already-completed prefix. The refused operation
            // is the first atomic dependency update, independently bounded in
            // failure_dependency_exact_precharge_and_one_short_are_atomic.
            let a = ready(checked_cycle_with_caller(false));
            let a_work = a.predecessor.finalization_budget.as_ref().unwrap().work[0];
            let scope = a
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let mut independent_start = 0;
            let mut prefix = None;
            let stage = if independent { 30 } else { 20 };
            let probe = a
                .complete_behavior_checked(
                    Budgets::default(),
                    |at| {
                        if at == 2 {
                            independent_start = scope.snapshot().work[1].iter().sum::<u64>();
                        }
                        if at == stage {
                            prefix = Some(if independent {
                                scope.snapshot().work[1].iter().sum::<u64>() - independent_start
                            } else {
                                a_work + scope.snapshot().combined - before.combined
                            });
                            return Err(Error::Malformed("closure prefix probe"));
                        }
                        Ok(())
                    },
                    |_, _| Ok(()),
                )
                .unwrap_err();
            assert_eq!(probe.error, Error::Malformed("closure prefix probe"));
            let limit = usize::try_from(prefix.unwrap()).unwrap();
            drop(probe);

            let candidate = checked_cycle_with_caller(false);
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let identity = a.identity.bytes.to_vec();
            let before = a.predecessor.accounting();
            let mut limits = Budgets::default();
            let resource = if independent {
                BResource::ReconstructionWork
            } else {
                BResource::AggregateWork
            };
            limits.limits[resource.index()] = limit;
            let mut reached = false;
            let failure = a
                .complete_behavior_checked(
                    limits,
                    |at| {
                        if at == stage {
                            reached = true;
                        }
                        assert_ne!(at, stage + 1, "denied update executed");
                        Ok(())
                    },
                    |_, _| Ok(()),
                )
                .unwrap_err();
            assert!(reached, "closure boundary not reached: {:?}", failure.error);
            assert!(
                matches!(failure.error,Error::BehaviorLimit{resource:r,..} if r==resource),
                "{:?}",
                failure.error
            );
            assert_eq!(failure.predecessor.identity.bytes.as_ref(), identity);
            assert_eq!(
                failure.predecessor.predecessor.accounting().live,
                before.live
            );
            let spent = failure.predecessor.predecessor.accounting().combined - before.combined;
            assert_eq!(
                failure.predecessor.behavior_budget.as_ref().unwrap().work[0],
                spent
            );
            assert!(spent > 0);
            let retried = failure
                .predecessor
                .complete_behavior_checked(limits, |_| Ok(()), |_, _| Ok(()))
                .unwrap_err();
            assert!(
                retried.predecessor.predecessor.accounting().combined >= before.combined + spent
            );
            custody.check(&recover(retried.predecessor));
        }
    });
}

pub(super) fn publication_scalar() -> Session {
    ready(textual("textual_source_scalar"))
        .complete_behavior()
        .unwrap()
}

// G2 indexed scheduler (GSI-02): owning routes under the frozen predecessor
// scheduler keep the same projection, completion and A identity bytes.
#[test]
fn i3c_ea4b_indexed_scheduler_matches_frozen_predecessor_on_owning_routes() {
    use crate::compiler::effect_resolution::completed_behavior::scheduler_tests::with_predecessor_scheduler;
    stack512(|| {
        let subjects: [fn() -> PrivateCallableMaterializedV5CandidateV1; 9] = [
            || {
                fixture(
                    MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                    vec![],
                )
            },
            || textual("textual_source_scalar"),
            || textual("forward_call"),
            nontrivial_chain,
            || selected_traversal(true, false),
            || selected_traversal(false, false),
            iteration,
            || checked_cycle_with_caller(false),
            || checked_cycle_with_caller(true),
        ];
        for subject in subjects {
            let candidate = subject();
            let custody = Custody::take(&candidate);
            let new = ready(candidate).complete_behavior().unwrap();
            let a = ready(subject());
            let old = with_predecessor_scheduler(|| a.complete_behavior()).unwrap();
            let s = new
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .independent();
            same_source(&s, &old.projection, &new.projection).unwrap();
            same_completion(&s, &old.completed, &new.completed).unwrap();
            assert_eq!(
                old.predecessor.identity.bytes.as_ref(),
                new.predecessor.identity.bytes.as_ref()
            );
            custody.check(&recover(new.into_finalization()));
        }
    });
}

// G2 indexed scheduler private physical controls (GSI-R3..R10, R12). P is the
// Scope accounting at scheduler entry. `keyed_prefix` derives it from the setup
// source and the meter rules; every run asserts the observed entry equals it, and
// every limit is set from it. The scheduler's own amounts are the ACCOUNTING.md
// hand census for keys [c,b,a] and pair (0,1): schedule [2,1,0], three rank
// comparisons and swaps, one heap comparison and two heap swaps.
const THREE_KEYS: [&[u8]; 3] = [b"c", b"b", b"a"];
const THREE_PAIRS: [(u32, u32); 1] = [(0, 1)];

fn keyed_store(limits: Limits) -> Store {
    Store {
        scope: Scope::new(limits).unwrap(),
        budget: Budget::new(Budgets::default()).unwrap(),
    }
}

/// The Scope accounting when `keyed_schedule` reaches the scheduler, derived
/// rather than observed. `Scope::new` reserves VISIT 1, CLEANUP 1 and
/// `METER_PAYLOAD` live bytes. The setup (`scheduler_tests::keyed_run`) then
/// reserves the order buffer (C u32), the raw-component buffer (C records whose
/// elements own buffers, so CLEANUP C + 1), one single-u32 member buffer per
/// component, and the pair buffer (D pairs). Each positive capacity costs its
/// CLEANUP and requested live bytes; a zero capacity costs nothing. Every push
/// (C order, C member, C raw, D pair) costs VISIT 1. No other coordinate is used.
fn keyed_prefix(components: usize, pairs: usize) -> Accounting {
    let (raw, pair) = kernel::scheduler_tests::keyed_setup_layout::<Store>();
    let (c, d) = (components as u64, pairs as u64);
    let mut work = [[0; 7]; 2];
    work[0][VISIT] = 1 + 3 * c + d;
    work[0][CLEANUP] = 1 + if c > 0 { 2 * c + 2 } else { 0 } + u64::from(d > 0);
    let live = METER_PAYLOAD + 8 * c + c * raw as u64 + d * pair as u64;
    Accounting {
        work,
        combined: work[0][VISIT] + work[0][CLEANUP],
        live,
        peak: live,
    }
}

fn keyed_run(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    store: &mut Store,
) -> (kernel::ResultOf<Vec<u32>, Store>, Accounting) {
    let mut entry = None;
    let result = kernel::scheduler_tests::keyed_schedule(keys, pairs, store, |s| {
        entry = Some(s.scope.snapshot());
    });
    (result, entry.unwrap())
}

/// One lane-A coordinate limited to the derived prefix plus `headroom`.
fn coordinate_run(
    keys: &[&[u8]],
    pairs: &[(u32, u32)],
    coordinate: usize,
    headroom: u64,
) -> (kernel::ResultOf<Vec<u32>, Store>, u64) {
    let prefix = keyed_prefix(keys.len(), pairs.len());
    let mut limits = Limits::default();
    limits.work[0][coordinate] = prefix.work[0][coordinate] + headroom;
    let (result, entry) = keyed_run(keys, pairs, &mut keyed_store(limits));
    assert_eq!(entry, prefix);
    (result, prefix.work[0][coordinate])
}

fn refused(
    result: &kernel::ResultOf<Vec<u32>, Store>,
    resource: usize,
    prior: u64,
    amount: u64,
    limit: u64,
) -> bool {
    matches!(
        result,
        Err(kernel::Error::Backend(Error::Limit {
            lane: Lane::A,
            resource: r,
            prior: p,
            amount: a,
            limit: l,
        })) if (*r, *p, *a, *l) == (resource, prior, amount, limit)
    )
}

#[test]
fn i3c_ea4b_indexed_scheduler_private_physical_census_is_exact() {
    let p = keyed_prefix(3, 1);
    assert_eq!(
        (p.work[0][VISIT], p.work[0][CLEANUP], p.combined),
        (11, 10, 21)
    );
    let mut store = keyed_store(Limits::default());
    let (result, entry) = keyed_run(&THREE_KEYS, &THREE_PAIRS, &mut store);
    assert_eq!(entry, p);
    assert_eq!(result.unwrap(), [2, 1, 0]);
    let after = store.scope.snapshot();
    let spent = [READ, WRITE, COMPARE, VISIT, LOOKUP, GRAPH, CLEANUP]
        .map(|coordinate| after.work[0][coordinate] - p.work[0][coordinate]);
    assert_eq!(spent, [0, 40, 54, 87, 1, 6, 6]);
    assert_eq!(after.combined - p.combined, 194);
    assert_eq!(after.peak - p.live, 68);
    assert_eq!(store.budget.counts[0][BResource::SccWork.index()], 61);
    assert_eq!(store.budget.counts[0][BResource::AggregateWork.index()], 61);
}

// GSI-R3: cumulative combined work P + 194 = 215 / 214, then fresh behavior
// windows on each lane. A window opened at scheduler entry has no own prefix.
#[test]
fn i3c_ea4b_indexed_scheduler_combined_and_behavior_windows_exact_and_one_short() {
    let p = keyed_prefix(3, 1);
    assert_eq!(p.combined, 21);
    for limit in [215, 214] {
        let mut limits = Limits::default();
        limits.combined = limit;
        let mut store = keyed_store(limits);
        let (result, entry) = keyed_run(&THREE_KEYS, &THREE_PAIRS, &mut store);
        assert_eq!(entry, p);
        if limit == 215 {
            assert_eq!(result.unwrap(), [2, 1, 0]);
        } else {
            // The refused charge is the final schedule guard.
            assert!(refused(&result, 7, 214, 1, 214));
            assert_eq!(store.budget.counts[0][BResource::SccWork.index()], 60);
        }
    }
    for (independent, remaining, refusal) in [
        (false, [194, 0], None),
        (false, [193, 0], Some(BResource::AggregateWork)),
        (true, [194, 194], None),
        (true, [193, 194], Some(BResource::AggregateWork)),
        (true, [194, 193], Some(BResource::ReconstructionWork)),
    ] {
        let mut store = keyed_store(Limits::default());
        if independent {
            store.scope = store.scope.independent();
        }
        let mut window = None;
        let result =
            kernel::scheduler_tests::keyed_schedule(&THREE_KEYS, &THREE_PAIRS, &mut store, |s| {
                window = Some(s.scope.behavior_window(remaining).unwrap());
            });
        let spent = window.unwrap().finish();
        let lane_i = u64::from(independent);
        match refusal {
            None => {
                assert_eq!(result.unwrap(), [2, 1, 0]);
                assert_eq!(spent, [194, 194 * lane_i]);
            }
            Some(resource) => {
                assert!(matches!(
                    result,
                    Err(kernel::Error::Backend(Error::BehaviorLimit { resource: r, limit: 193 }))
                        if r == resource
                ));
                assert_eq!(spent, [193, 193 * lane_i]);
            }
        }
    }
}

// GSI-R4 and GSI-R5: requested live payload and one positive scalar buffer,
// against the derived prefix.
#[test]
fn i3c_ea4b_indexed_scheduler_live_and_cleanup_reservations_exact_and_one_short() {
    let p = keyed_prefix(3, 1);
    let three = |live: u64| {
        let mut limits = Limits::default();
        limits.live = p.live + live;
        let mut store = keyed_store(limits);
        let (result, entry) = keyed_run(&THREE_KEYS, &THREE_PAIRS, &mut store);
        assert_eq!(entry, p);
        (result, store)
    };
    let (result, _) = three(68);
    assert_eq!(result.unwrap(), [2, 1, 0]);
    // Schedule, work, priority, remaining and offsets hold 64 bytes; the users
    // reservation is refused before storage. Entry and six reserves are spent.
    let (result, store) = three(67);
    assert!(refused(&result, 8, p.live + 64, 4, p.live + 67));
    assert_eq!(store.budget.counts[0][BResource::SccWork.index()], 7);
    let after = store.scope.snapshot();
    assert_eq!(after.work[0][CLEANUP] - p.work[0][CLEANUP], 5);
    assert_eq!(after.peak, p.live + 64);

    let one: [&[u8]; 1] = [b"x"];
    let q = keyed_prefix(1, 0);
    assert_eq!(
        (q.work[0][VISIT], q.work[0][CLEANUP], q.combined),
        (4, 5, 9)
    );
    let single = |cleanup: Option<u64>, live: Option<u64>| {
        let mut limits = Limits::default();
        if let Some(headroom) = cleanup {
            limits.work[0][CLEANUP] = q.work[0][CLEANUP] + headroom;
        }
        if let Some(headroom) = live {
            limits.live = q.live + headroom;
        }
        let mut store = keyed_store(limits);
        let (result, entry) = keyed_run(&one, &[], &mut store);
        assert_eq!(entry, q);
        (result, store.budget.counts[0][BResource::SccWork.index()])
    };
    // The schedule buffer is admitted and the work buffer refused, or the
    // schedule buffer itself is refused after its reserve event.
    let (result, scc) = single(Some(1), None);
    assert!(refused(&result, CLEANUP, 6, 1, 6));
    assert_eq!(scc, 3);
    let (result, scc) = single(Some(0), None);
    assert!(refused(&result, CLEANUP, 5, 1, 5));
    assert_eq!(scc, 2);
    let (result, scc) = single(None, Some(4));
    assert!(refused(&result, 8, q.live + 4, 4, q.live + 4));
    assert_eq!(scc, 3);
    let (result, scc) = single(None, Some(3));
    assert!(refused(&result, 8, q.live, 4, q.live + 3));
    assert_eq!(scc, 2);
    // A zero-capacity schedule has no cleanup or payload fee.
    let z = keyed_prefix(0, 0);
    assert_eq!(
        (z.work[0][VISIT], z.work[0][CLEANUP], z.combined),
        (1, 1, 2)
    );
    let mut limits = Limits::default();
    limits.work[0][CLEANUP] = z.work[0][CLEANUP];
    limits.live = z.live;
    let mut store = keyed_store(limits);
    let (result, entry) = keyed_run(&[], &[], &mut store);
    assert_eq!(entry, z);
    assert_eq!(result.unwrap(), Vec::<u32>::new());
    assert_eq!(store.budget.counts[0][BResource::SccWork.index()], 2);
}

// GSI-R6..R10: framed comparison, scalar comparison, swap and pop boundaries.
#[test]
fn i3c_ea4b_indexed_scheduler_compare_lookup_write_and_graph_exact_and_one_short() {
    // Lengths 256 and 1: the 16 length-frame bytes decide; no content debit.
    let long = [b'z'; 256];
    let framed: [&[u8]; 2] = [b"m", &long];
    let (result, _) = coordinate_run(&framed, &[], COMPARE, 16);
    assert_eq!(result.unwrap(), [1, 0]);
    let (result, p) = coordinate_run(&framed, &[], COMPARE, 15);
    assert!(refused(&result, COMPARE, p, 16, p + 15));
    // Equal one-byte lengths: 16 + 2; one short retains the accepted 16.
    let (result, p) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, COMPARE, 18);
    assert!(refused(&result, COMPARE, p + 18, 16, p + 18));
    let (result, p) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, COMPARE, 17);
    assert!(refused(&result, COMPARE, p + 16, 2, p + 17));
    // The one heap comparison.
    let (result, _) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, LOOKUP, 1);
    assert_eq!(result.unwrap(), [2, 1, 0]);
    let (result, p) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, LOOKUP, 0);
    assert!(refused(&result, LOOKUP, p, 1, p));
    // First rank-sort swap, then first ready-heap swap after three sort swaps.
    for (headroom, prior) in [(8, 8), (7, 0), (32, 32), (31, 24)] {
        let (result, p) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, WRITE, headroom);
        assert!(refused(&result, WRITE, p + prior, 8, p + headroom));
    }
    let (result, _) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, WRITE, 40);
    assert_eq!(result.unwrap(), [2, 1, 0]);
    // First cursor-reuse pop, then first ready pop after three reuse pops.
    for (headroom, prior) in [(1, 1), (0, 0), (4, 4), (3, 3)] {
        let (result, p) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, GRAPH, headroom);
        assert!(refused(&result, GRAPH, p + prior, 1, p + headroom));
    }
    let (result, _) = coordinate_run(&THREE_KEYS, &THREE_PAIRS, GRAPH, 6);
    assert_eq!(result.unwrap(), [2, 1, 0]);
}

// GSI-R12: the allocation byte product is checked before any reservation.
#[test]
fn i3c_ea4b_indexed_scheduler_allocation_size_overflow_is_structured() {
    let mut store = keyed_store(Limits::default());
    let before = store.scope.snapshot();
    assert_eq!(
        <Store as Backend>::buffer::<u32>(&mut store, usize::MAX / 2 + 1).err(),
        Some(Error::Overflow)
    );
    assert_eq!(store.scope.snapshot(), before);
}
