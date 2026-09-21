use super::super::super::super::super::super::super::tests::{
    DirectFixtureKind, acyclic_direct_chain_fixture, current_closure_fixture,
    cyclic_direct_fixture, direct_fixture, iterate_direct_fixture,
};
use super::super::super::super::super::tests::{Custody, fixture, stack512, textual};
use super::super::tests::{initializer, prepare};
use super::*;
use crate::compiler::effect_audit::{
    OrderedFailureExpr, RecoverableFailureIdentity as F, SemanticEffectExpr,
    SemanticEffectIdentity as E, Totality,
};
use crate::pcg::arena::MonoCatGraph;
use crate::pcg::primitive::PrimitiveId;

pub(super) fn resolve(candidate: PrivateCallableMaterializedV5CandidateV1) -> Resolved {
    prepare(candidate)
        .build()
        .unwrap()
        .resolve(Limits::default())
        .unwrap()
}
pub(super) fn nontrivial_chain() -> PrivateCallableMaterializedV5CandidateV1 {
    let (mut module, ordinals) = acyclic_direct_chain_fixture(3);
    let terminal = ordinals[2].0;
    let root = module.definitions[terminal].root;
    module.graph.nodes[root] = MonoCatNode::CatPrimitive {
        primitive: PrimitiveId::I64NegChecked,
        arity: 1,
    };
    // P rederives authority; restored V4 is not the EA predecessor.
    module.callable_topology = None;
    fixture(module, ordinals)
}

#[test]
fn i3b_ea3_scalar_is_resolved_and_returns_the_whole_predecessor() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let inputs = Inputs::begin(
            prepare_private_i3a_v3(candidate, Limits::default()).unwrap(),
            Limits::default(),
        )
        .unwrap();
        let stage = Preparation::begin(inputs, BoundRequest::NoExplicitClaims, Limits::default())
            .unwrap()
            .build()
            .unwrap();
        let resolved = stage.resolve(Limits::default()).unwrap();
        assert_eq!(resolved.product.definitions.len(), 1);
        assert_eq!(
            get_row(&resolved.product, 0, 0).unwrap().value.summary,
            OperationalSummary::total_and_observation_free()
        );
        let restored = resolved
            .into_ea2()
            .into_preparation()
            .into_inputs()
            .into_predecessor();
        custody.check(&restored.candidate);
    });
}

#[test]
fn i3b_ea3_known_callee_contributes_failure_without_explicit_bounds() {
    stack512(|| {
        let result = resolve(nontrivial_chain());
        for (i, def) in result.product.definitions.iter().enumerate() {
            let value = &get_row(&result.product, i, 0).unwrap().value;
            assert_eq!(value.summary.failure.totality, Totality::StatusPartial);
            assert_eq!(
                value.summary.failure.ordered_failures,
                OrderedFailureExpr::PrioritizedCases(Box::new([F::IntegerOverflow]))
            );
            assert!(!value.unknown && value.entries.is_empty());
            assert_eq!(
                def.as_ref().unwrap().may_fail,
                MayFail {
                    bits: 1,
                    unknown: false
                }
            );
        }
        println!("EI57 checked-neg chain3 {:?}", result.accounting());
    });
}

#[test]
fn i3b_ea3_recursive_equations_propagate_failures_without_proving_termination() {
    stack512(|| {
        let (mut module, ordinals) = cyclic_direct_fixture(3);
        let root = module.definitions[ordinals[0].0].root;
        let MonoCatNode::CatApplyStatic { args, .. } = module.graph.nodes[root] else {
            panic!()
        };
        module.graph.nodes[args] = MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegChecked,
            arity: 1,
        };
        module.callable_topology = None;
        let result = resolve(fixture(module, ordinals));
        assert_eq!(result.product.components.len(), 1);
        for (i, def) in result.product.definitions.iter().enumerate() {
            let value = &get_row(&result.product, i, 0).unwrap().value;
            assert_eq!(value.summary.failure.totality, Totality::GeneralRecursive);
            assert!(!value.entries.is_empty());
            assert!(!value.unknown);
            assert_eq!(
                def.as_ref().unwrap().may_fail,
                MayFail {
                    bits: 1,
                    unknown: false
                }
            );
        }
        println!(
            "EI57 recursive checked-neg cycle3 {:?}",
            result.accounting()
        );
    });
}

#[test]
fn i3b_ea3_actual_source_corpus_and_initializer_keep_their_roles() {
    stack512(|| {
        for (label, candidate) in [
            (
                "empty",
                fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            ),
            ("compose_order", textual("compose_order")),
            ("forward_call", textual("forward_call")),
            ("initializer", initializer()),
        ] {
            let custody = Custody::take(&candidate);
            let result = resolve(candidate);
            let mut initializer_calls = 0;
            for (d, def) in result.predecessor.definitions.iter().enumerate() {
                for (i, row) in def.records.iter().enumerate() {
                    if matches!(
                        row.symbolic,
                        Symbolic::Call {
                            role: CallRole::InitializerEntry,
                            ..
                        }
                    ) {
                        initializer_calls += 1;
                        let r = get_row(&result.product, d, i).unwrap();
                        let [
                            Target::Body {
                                definition,
                                arm: None,
                                recursive: false,
                                ..
                            },
                        ] = r.targets.as_ref()
                        else {
                            panic!("initializer must resolve its exact body")
                        };
                        let module = result
                            .predecessor
                            .preparation
                            .inputs
                            .predecessor
                            .candidate
                            .source
                            .module();
                        let target = result.predecessor.definitions[*definition].definition;
                        assert!(
                            module
                                .callable_signatures
                                .by_definition
                                .get(target)
                                .and_then(|x| *x)
                                .is_none()
                        );
                        assert_eq!(
                            r.value.summary,
                            get_row(&result.product, *definition, 0)
                                .unwrap()
                                .value
                                .summary
                        );
                    }
                }
            }
            assert_eq!(initializer_calls, usize::from(label == "initializer"));
            println!(
                "EI57 {label}: definitions={} {:?}",
                result.product.definitions.len(),
                result.accounting()
            );
            custody.check(
                &result
                    .into_ea2()
                    .into_preparation()
                    .into_inputs()
                    .into_predecessor()
                    .candidate,
            );
        }
        for (module, ordinals) in [
            direct_fixture(DirectFixtureKind::TailSelf, 0),
            direct_fixture(DirectFixtureKind::TailOther, 0),
            current_closure_fixture(),
        ] {
            let result = resolve(fixture(module, ordinals));
            assert!(!result.product.definitions.is_empty());
        }
    });
}

#[test]
fn i3b_ea3_composition_uses_execution_order_not_reverse_calculation_order() {
    stack512(|| {
        let s = Scope::new(Limits::default()).unwrap();
        let inner = Value::local(
            &s,
            &OperationalSummary {
                effects: SemanticEffectExpr::Event(E::ExternalInputRead),
                ..OperationalSummary::total_and_observation_free()
            },
        )
        .unwrap();
        let outer = Value::local(
            &s,
            &OperationalSummary {
                effects: SemanticEffectExpr::Event(E::StandardOutputWrite),
                ..OperationalSummary::total_and_observation_free()
            },
        )
        .unwrap();
        let result = Value::combine(&s, &[&inner, &outer], false).unwrap();
        assert_eq!(
            result.summary.effects,
            SemanticEffectExpr::Seq(Box::new([
                SemanticEffectExpr::Event(E::ExternalInputRead),
                SemanticEffectExpr::Event(E::StandardOutputWrite)
            ]))
        );
        let choice = Value::combine(&s, &[&inner, &outer], true).unwrap();
        assert_eq!(
            choice.summary.effects,
            SemanticEffectExpr::Choice(Box::new([
                SemanticEffectExpr::Event(E::ExternalInputRead),
                SemanticEffectExpr::Event(E::StandardOutputWrite)
            ]))
        );
        let unknown = Value::unknown(&s).unwrap();
        assert!(unknown.unknown && unknown.summary.failure.totality == Totality::Unknown);
        assert_eq!(unknown.summary.effects, SemanticEffectExpr::UnknownOrdered);
    });
}

#[test]
fn i3b_ea3_invalid_iterate_sum_preserves_ea2() {
    stack512(|| {
        let (module, ordinals) = iterate_direct_fixture();
        let candidate = fixture(module, ordinals);
        let custody = Custody::take(&candidate);
        let stage = prepare(candidate).build().unwrap();
        let bytes = stage.identity.bytes.to_vec();
        let failure = stage.resolve(Limits::default()).unwrap_err();
        assert_eq!(failure.error, Error::Malformed("EA-3D step sum"));
        assert_eq!(&*failure.predecessor.identity.bytes, bytes);
        assert_eq!(
            failure
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .snapshot()
                .live,
            METER_PAYLOAD
        );
        custody.check(
            &failure
                .predecessor
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );
    });
}

#[test]
fn i3b_ea3_every_late_failure_restores_full_ea2_and_spent_retry_scope() {
    stack512(|| {
        for selected in [
            ResolutionPhase::Construction,
            ResolutionPhase::IndependentCheck,
            ResolutionPhase::Publish,
        ] {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let stage = prepare(candidate).build().unwrap();
            let original = stage.identity.bytes.to_vec();
            let query = stage.query_accounting();
            let prior = stage.accounting();
            let failure = stage
                .resolve_checked(Limits::default(), |phase| {
                    if phase == selected {
                        Err(Error::Malformed("injected EA-3 late"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap_err();
            assert_eq!(failure.phase, selected);
            let stage = failure.predecessor;
            assert_eq!(stage.identity.bytes.as_ref(), original);
            assert_eq!(stage.query_accounting(), query);
            assert_eq!(stage.accounting(), prior);
            let spent = stage.resolution_scope.as_ref().unwrap().snapshot();
            assert_eq!(spent.live, METER_PAYLOAD);
            assert!(spent.combined > 0);
            let mut changed = Limits::default();
            changed.combined -= 1;
            let policy = stage.resolve(changed).unwrap_err();
            assert_eq!(policy.error, Error::Policy);
            assert_eq!(
                policy
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap()
                    .snapshot(),
                spent
            );
            let result = policy.predecessor.resolve(Limits::default()).unwrap();
            assert!(result.accounting().combined > spent.combined);
            let scope = result
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let restored = result.into_ea2();
            assert_eq!(scope.snapshot().live, METER_PAYLOAD);
            custody.check(
                &restored
                    .into_preparation()
                    .into_inputs()
                    .into_predecessor()
                    .candidate,
            );
        }
    });
}

#[test]
fn i3b_ea3_independent_check_rejects_reencoded_wrong_failure_and_target() {
    stack512(|| {
        let mut result = resolve(nontrivial_chain());
        let stage = &result.predecessor;
        let s = stage.resolution_scope.as_ref().unwrap().independent();
        result.product.definitions[0]
            .as_mut()
            .unwrap()
            .may_fail
            .bits = 0;
        let l = layout(&s, stage).unwrap();
        for &component in stage
            .preparation
            .inputs
            .predecessor
            .operational
            .order
            .iter()
        {
            result.product.components[component] =
                Some(component_identity(&s, stage, &l, &result.product, component).unwrap());
        }
        assert_eq!(
            independently_check(&s, stage, &result.product),
            Err(Error::Malformed("EA-3 failure closure"))
        );
        let mut result = resolve(nontrivial_chain());
        let s = result
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .independent();
        let call = result
            .product
            .definitions
            .iter_mut()
            .filter_map(Option::as_mut)
            .flat_map(|d| d.rows.iter_mut().filter_map(Option::as_mut))
            .find(|r| !r.targets.is_empty())
            .unwrap();
        call.targets[0] = Target::Open { dependency: 0 };
        assert_eq!(
            independently_check(&s, &result.predecessor, &result.product),
            Err(Error::Malformed("EA-3 target mismatch"))
        );
    });
}

#[test]
fn i3b_ea3_stage_exact_limits_one_under_and_checked_arithmetic() {
    stack512(|| {
        let make = || prepare(textual("textual_source_scalar")).build().unwrap();
        let measured = make().resolve(Limits::default()).unwrap().accounting();
        let exact = Limits {
            work: measured.work,
            combined: measured.combined,
            live: measured.peak,
            ..Limits::default()
        };
        assert_eq!(make().resolve(exact).unwrap().accounting(), measured);
        for field in 0..3 {
            let mut limits = exact;
            match field {
                0 => limits.combined -= 1,
                1 => limits.live -= 1,
                _ => limits.work[1][COMPARE] -= 1,
            }
            let failure = make().resolve(limits).unwrap_err();
            assert!(matches!(failure.error, Error::Limit { .. }));
            assert_eq!(
                failure
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap()
                    .snapshot()
                    .live,
                METER_PAYLOAD
            );
        }
        let mut count = usize::MAX;
        assert_eq!(bump(&mut count, 1, usize::MAX), Err(Error::Overflow));
        assert_eq!(count, usize::MAX);
        let mut count = 65_535;
        bump(&mut count, 1, 65_536).unwrap();
        assert!(bump(&mut count, 1, 65_536).is_err());
        assert_eq!(count, 65_536);
    });
}

#[test]
fn i3b_ea3_dependency_limit_precedes_target_storage() {
    stack512(|| {
        let stage = prepare(nontrivial_chain()).build().unwrap();
        let s = Scope::new(Limits::default()).unwrap();
        let l = layout(&s, &stage).unwrap();
        let (definition, row) = stage
            .definitions
            .iter()
            .enumerate()
            .find_map(|(d, def)| {
                def.records
                    .iter()
                    .find(|r| matches!(r.symbolic, Symbolic::Call { .. }))
                    .map(|r| (d, r))
            })
            .unwrap();
        let mut census = Census {
            external: semantics::RecursiveOperationalResolutionLimits::default()
                .maximum_external_dependencies,
            ..Census::default()
        };
        let before = s.snapshot();
        assert!(matches!(
            targets(&s, &stage, &l, definition, row, false, &mut census),
            Err(Error::Malformed("EA-3 resolution limit"))
        ));
        assert_eq!(s.snapshot().live, before.live);
        assert_eq!(s.snapshot().work[0][WRITE], before.work[0][WRITE]);
    });
}

#[test]
fn i3b_ea3_resource_change_updates_only_relying_local_record() {
    stack512(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
        let (one, owner) = curry_fixture(false, 1);
        let (two, owner2) = curry_fixture(false, 2);
        let one = resolve(fixture(one, vec![(owner, 1)]));
        let two = resolve(fixture(two, vec![(owner2, 1)]));
        assert_ne!(one.identity.bytes.as_ref(), two.identity.bytes.as_ref());
        let mut equal = 0;
        let mut changed = 0;
        for (a, b) in one
            .product
            .components
            .iter()
            .zip(two.product.components.iter())
        {
            if a.as_ref().unwrap().bytes.as_ref() == b.as_ref().unwrap().bytes.as_ref() {
                equal += 1;
            } else {
                changed += 1;
            }
        }
        assert!(
            equal > 0 && changed > 0,
            "unaffected helper remains local; construction resource is not erased"
        );
    });
}
