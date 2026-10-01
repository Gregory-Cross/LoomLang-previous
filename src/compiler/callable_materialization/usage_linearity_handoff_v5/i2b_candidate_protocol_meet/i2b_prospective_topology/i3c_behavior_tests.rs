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
    let (module, ordinals) = traversal_source(option, true, recursive, false, false);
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
// its first callback. Change only that callback to wrapping for the asymmetric
// case; the second callback already wraps. Keep the owner checked-negation.
pub(super) fn traversal_with_wrapping_callbacks(
    option: bool,
) -> PrivateCallableMaterializedV5CandidateV1 {
    use crate::pcg::primitive::PrimitiveId;

    let (mut module, ordinals) = traversal_source(option, true, false, false, false);
    for &(callback, _) in ordinals.iter().take(2) {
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
