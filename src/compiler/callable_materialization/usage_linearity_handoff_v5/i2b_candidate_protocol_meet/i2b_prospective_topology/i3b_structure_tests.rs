use super::super::super::super::super::super::tests::{
    DirectFixtureKind, acyclic_direct_chain_fixture, current_closure_fixture,
    cyclic_direct_fixture, direct_fixture, entry_v1_real_direct_source, iterate_direct_fixture,
    many_parallel_direct_fixture,
};
use super::super::super::super::tests::{Custody, commit, fixture, stack512, textual};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::static_reference_origin_fixture;
use crate::pcg::arena::MonoCatGraph;

fn inputs(candidate: PrivateCallableMaterializedV5CandidateV1) -> Inputs {
    Inputs::begin(
        prepare_private_i3a_v3(candidate, Limits::default()).unwrap(),
        Limits::default(),
    )
    .unwrap()
}
pub(super) fn prepare(candidate: PrivateCallableMaterializedV5CandidateV1) -> Preparation {
    Preparation::begin(
        inputs(candidate),
        BoundRequest::NoExplicitClaims,
        Limits::default(),
    )
    .unwrap()
}
pub(super) fn initializer() -> PrivateCallableMaterializedV5CandidateV1 {
    let (source, ordinals, _, _) = entry_v1_real_direct_source(1, false);
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    session.derivation_profile =
        super::super::super::super::super::dimension_acquisition::complete::SelectedProfile::entry(
        );
    commit(session)
}
fn exercise(candidate: PrivateCallableMaterializedV5CandidateV1, label: &str) {
    let custody = Custody::take(&candidate);
    let expected_calls = candidate.behavior_witness.occurrences.len();
    let expected_iterations = candidate.behavior_witness.iterations.len();
    let result = prepare(candidate).build().unwrap();
    let mut calls = 0;
    let mut iterations = 0;
    let mut records = 0;
    for def in result.definitions.iter() {
        records += def.records.len();
        for row in def.records.iter() {
            match row.symbolic {
                Symbolic::Structural => (),
                Symbolic::Call { .. } => calls += 1,
                Symbolic::Iteration { .. } => iterations += 1,
            }
        }
    }
    assert_eq!((calls, iterations), (expected_calls, expected_iterations));
    let query = result.query_accounting();
    let stage = result.accounting();
    assert!(stage.work[0][WRITE] > 0 && stage.work[1][WRITE] > 0);
    if records != 0 {
        assert!(query.work[0][READ] > 0 && query.work[1][READ] > 0);
    }
    println!(
        "EI56 {label}: definitions={} records={records} calls={calls} iterations={iterations} stage={stage:?} query={query:?}",
        result.definitions.len()
    );
    let prep = result.into_preparation();
    let scope = prep.scope.clone();
    let restored = prep.into_inputs().into_predecessor();
    assert_eq!(scope.snapshot().live, METER_PAYLOAD);
    custody.check(&restored.candidate);
}

#[test]
fn i3b_ea2_existing_finite_corpus_constructs_and_checks_real_records() {
    stack512(|| {
        exercise(
            fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            "empty",
        );
        for (label, (module, ordinals)) in [
            ("chain2", acyclic_direct_chain_fixture(2)),
            ("cycle2", cyclic_direct_fixture(2)),
            ("cycle4", cyclic_direct_fixture(4)),
            (
                "tail-other",
                direct_fixture(DirectFixtureKind::TailOther, 0),
            ),
            ("tail-self", direct_fixture(DirectFixtureKind::TailSelf, 0)),
            ("current", current_closure_fixture()),
            ("iterate", iterate_direct_fixture()),
        ] {
            exercise(fixture(module, ordinals), label);
        }
        for name in ["textual_source_scalar", "compose_order", "forward_call"] {
            exercise(textual(name), name);
        }
        for option in [false, true] {
            let (mut module, owner, helper) = static_reference_origin_fixture();
            if option {
                for (_, value) in module.graph.nodes.iter_mut() {
                    if let MonoCatNode::CatPrimitive { primitive, .. } = value {
                        if *primitive == crate::pcg::primitive::PrimitiveId::VectorMap {
                            *primitive = crate::pcg::primitive::PrimitiveId::OptionMap;
                        }
                    }
                }
            }
            // Unrelated restored V4 never supplies this stage's call authority.
            module.callable_topology = cyclic_direct_fixture(4).0.callable_topology.take();
            exercise(
                fixture(module, vec![(helper, 1), (owner, 2)]),
                if option { "option" } else { "vector" },
            );
        }
        exercise(initializer(), "real-inferred-initializer");
    });
}

#[test]
fn i3b_ea2_initializer_is_symbolic_execution_not_empty_or_open_invocation() {
    stack512(|| {
        let result = prepare(initializer()).build().unwrap();
        let calls: Vec<_> = result
            .definitions
            .iter()
            .flat_map(|d| d.records.iter())
            .filter(|r| matches!(r.symbolic, Symbolic::Call { .. }))
            .collect();
        assert_eq!(calls.len(), 1);
        assert!(matches!(
            calls[0].symbolic,
            Symbolic::Call {
                role: CallRole::InitializerEntry,
                ..
            }
        ));
        assert_eq!(
            calls[0].facts.intrinsic,
            crate::compiler::effect_audit::OperationalSummary::total_and_observation_free()
        );
        assert_eq!(
            calls[0].facts.composition,
            crate::compiler::effect_audit::OperationalComposition::EvaluateArgumentsThenDirectCall
        );
        // Empty intrinsic facts coexist with a retained symbolic call. Neither
        // this row nor the empty explicit-bound set claims a complete summary.
        assert_eq!(calls[0].children.len(), 1);
        assert!(matches!(
            calls[0].kind,
            plan::Kind::Call(plan::CallForm::Static)
        ));
    });
}

#[test]
fn i3b_ea2_compose_order_and_shared_nodes_use_actual_stage_paths() {
    stack512(|| {
        let stage = prepare(textual("compose_order")).build().unwrap();
        let mut compositions = 0;
        for def in stage.definitions.iter() {
            for row in def.records.iter() {
                if row.facts.composition
                    == crate::compiler::effect_audit::OperationalComposition::InnerThenOuter
                {
                    assert_eq!(
                        row.children.iter().map(|c| c.edge).collect::<Vec<_>>(),
                        [1, 0]
                    );
                    assert!(row.children[0].record < row.children[1].record);
                    for child in row.children.iter() {
                        assert_eq!(def.records[child.record].path.last(), Some(&child.edge));
                    }
                    compositions += 1;
                }
            }
        }
        assert!(compositions > 0);
        let (mut module, ordinals) = many_parallel_direct_fixture(2);
        let owner = ordinals[1].0;
        let root = module.definitions[owner].root;
        let MonoCatNode::CatFanout { left, right } = &mut module.graph.nodes[root] else {
            panic!("fanout");
        };
        *right = *left;
        let shared = *left;
        module.callable_topology = None;
        let stage = prepare(fixture(module, ordinals)).build().unwrap();
        let def = stage
            .definitions
            .iter()
            .find(|d| d.definition == owner)
            .unwrap();
        let rows: Vec<_> = def.records.iter().filter(|r| r.node == shared).collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(&*rows[0].path, &[0]);
        assert_eq!(&*rows[1].path, &[1]);
        assert_ne!(rows[0].symbolic, rows[1].symbolic);
    });
}

#[test]
fn i3b_ea2_rejected_explicit_claim_cannot_become_absent_on_retry() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let input = inputs(candidate);
        let query = input.accounting();
        let failure = Preparation::begin(
            input,
            BoundRequest::ExplicitClaimsSupplied,
            Limits::default(),
        )
        .unwrap_err();
        assert_eq!(failure.accounting, Accounting::default());
        assert_eq!(
            failure.error,
            Error::Malformed("V5 explicit operational claims are not installed")
        );
        let error = failure.error;
        let failure = Preparation::begin(
            failure.inputs,
            BoundRequest::NoExplicitClaims,
            Limits::default(),
        )
        .unwrap_err();
        assert_eq!(failure.error, error);
        assert_eq!(failure.inputs.accounting(), query);
        custody.check(&failure.inputs.into_predecessor().candidate);
    });
}

#[test]
fn i3b_ea2_preparation_failure_and_stage_failures_keep_custody_and_spent_accounts() {
    stack512(|| {
        for independent in [false, true] {
            let candidate = textual("forward_call");
            let custody = Custody::take(&candidate);
            let input = inputs(candidate);
            let old = input.accounting();
            let mut limits = Limits::default();
            if independent {
                limits.work[1][READ] = 0;
            } else {
                limits.live = METER_PAYLOAD;
            }
            let failure =
                Preparation::begin(input, BoundRequest::NoExplicitClaims, limits).unwrap_err();
            assert!(matches!(failure.error, Error::Limit { .. }));
            assert_eq!(failure.accounting.live, 0);
            assert_eq!(failure.inputs.accounting(), old);
            custody.check(&failure.inputs.into_predecessor().candidate);
        }
        for rejected in [Phase::Construction, Phase::IndependentCheck, Phase::Publish] {
            let candidate = textual("forward_call");
            let custody = Custody::take(&candidate);
            let prep = prepare(candidate);
            let resident = prep.accounting().live;
            let bounds = prep.bounds.bytes.as_ptr();
            let prior = prep.query_accounting();
            let failure = prep
                .build_checked(StructuralOperationalLimits::default(), |phase| {
                    if phase == rejected {
                        Err(Error::Malformed("injected lifecycle boundary"))
                    } else {
                        Ok(())
                    }
                })
                .unwrap_err();
            assert_eq!(failure.phase, rejected);
            assert_eq!(
                failure.error,
                Error::Malformed("injected lifecycle boundary")
            );
            assert_eq!(failure.preparation.accounting().live, resident);
            assert_eq!(failure.preparation.bounds.bytes.as_ptr(), bounds);
            let spent = failure.preparation.query_accounting();
            assert!(spent.combined >= prior.combined);
            if rejected != Phase::Construction {
                assert!(spent.combined > prior.combined);
            }
            let stage = failure.preparation.build().unwrap();
            assert!(stage.query_accounting().combined > spent.combined);
            let restored = stage.into_preparation().into_inputs().into_predecessor();
            custody.check(&restored.candidate);
        }
    });
}

#[test]
fn i3b_ea2_independent_checker_rejects_resigned_wrong_paths_bindings_and_intervals() {
    stack512(|| {
        for mutation in 0..4 {
            let mut stage = prepare(initializer()).build().unwrap();
            let prep = &stage.preparation;
            let def = stage
                .definitions
                .iter_mut()
                .find(|d| {
                    d.records
                        .iter()
                        .any(|r| matches!(r.symbolic, Symbolic::Call { .. }))
                })
                .unwrap();
            let index = def
                .records
                .iter()
                .position(|r| matches!(r.symbolic, Symbolic::Call { .. }))
                .unwrap();
            match mutation {
                0 => {
                    if let Symbolic::Call { role, .. } = &mut def.records[index].symbolic {
                        *role = CallRole::Invocation;
                    }
                }
                1 => def.records[index].children[0].edge = 1,
                2 => def.records[index].children[0].record = index,
                3 => {
                    def.records[index].facts.composition =
                        crate::compiler::effect_audit::OperationalComposition::Leaf;
                }
                _ => unreachable!(),
            }
            def.identity =
                definition_identity(&prep.scope, prep, &def.owner, &def.records).unwrap();
            stage.identity = stage_identity(&prep.scope, prep, &stage.definitions).unwrap();
            assert!(matches!(
                verify(
                    prep,
                    &stage.definitions,
                    &stage.identity,
                    StructuralOperationalLimits::default()
                ),
                Err(Error::Malformed(_))
            ));
        }
    });
}

#[test]
fn i3b_ea2_finite_kernel_precharge_exact_one_under_and_structural_overflow() {
    for cost in [
        kernel::construction_cost(),
        kernel::checking_cost(),
        kernel::local_cost(),
    ] {
        for lane in [Lane::A, Lane::I] {
            let index = if lane == Lane::A { 0 } else { 1 };
            let mut limits = Limits::default();
            limits.work[index] = cost.work;
            if lane == Lane::A {
                limits.work[0][VISIT] += 1;
                limits.work[0][CLEANUP] += 1;
            }
            limits.live = METER_PAYLOAD + cost.live;
            let owner = Scope::new(limits).unwrap();
            let scope = if lane == Lane::A {
                owner.clone()
            } else {
                owner.independent()
            };
            let lease = Lease::acquire(&scope, cost).unwrap();
            assert_eq!(scope.snapshot().live, limits.live);
            drop(lease);
            assert_eq!(scope.snapshot().live, METER_PAYLOAD);
            limits.work[index][READ] -= 1;
            let owner = Scope::new(limits).unwrap();
            let scope = if lane == Lane::A {
                owner.clone()
            } else {
                owner.independent()
            };
            let before = scope.snapshot();
            assert!(matches!(
                Lease::acquire(&scope, cost),
                Err(Error::Limit { resource: READ, .. })
            ));
            assert_eq!(scope.snapshot(), before);
        }
    }
    let limits = StructuralOperationalLimits::default();
    let mut census = Census::default();
    census.admit(63, limits).unwrap(); // Existing EA-2 depth is path length + 1.
    assert_eq!(
        census.admit(64, limits),
        Err(Error::Malformed("EA-2 structural limit"))
    );
    assert_eq!((census.occurrences, census.paths, census.work), (1, 63, 1));
    for (occurrences, paths, work, depth) in [
        (usize::MAX, 0, 0, 0),
        (0, usize::MAX, 0, 1),
        (0, 0, usize::MAX, 0),
        (0, 0, 0, usize::MAX),
    ] {
        let mut census = Census {
            occurrences,
            paths,
            work,
        };
        assert_eq!(census.admit(depth, limits), Err(Error::Overflow));
        assert_eq!(
            (census.occurrences, census.paths, census.work),
            (occurrences, paths, work)
        );
    }
}

#[test]
fn i3b_ea2_structural_endpoint_and_late_meter_denial_return_preparation() {
    stack512(|| {
        let prep = prepare(textual("textual_source_scalar"));
        let baseline = prep.accounting().live;
        let mut zero = StructuralOperationalLimits::default();
        zero.maximum_occurrences = 0;
        let failure = prep.build_checked(zero, |_| Ok(())).unwrap_err();
        assert_eq!(failure.error, Error::Malformed("EA-2 structural limit"));
        assert_eq!(failure.preparation.accounting().live, baseline);
        let stage = failure.preparation.build().unwrap();
        let mut exact = StructuralOperationalLimits::default();
        exact.maximum_occurrences = stage.definitions.iter().map(|d| d.records.len()).sum();
        exact.maximum_path_ordinals = stage
            .definitions
            .iter()
            .flat_map(|d| d.records.iter())
            .map(|r| r.path.len())
            .sum();
        exact.maximum_construction_work = exact.maximum_occurrences;
        let stage = stage
            .into_preparation()
            .build_checked(exact, |_| Ok(()))
            .unwrap();
        exact.maximum_construction_work -= 1;
        let failure = stage
            .into_preparation()
            .build_checked(exact, |_| Ok(()))
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("EA-2 structural limit"));
        assert_eq!(failure.preparation.accounting().live, baseline);
        // Empirical complete-stage endpoint replay, not an analytic bound proof.
        let stage = prepare(textual("textual_source_scalar")).build().unwrap();
        let peak = stage.accounting();
        let mut limits = Limits::default();
        limits.combined = peak.combined;
        let exact_stage = Preparation::begin(
            inputs(textual("textual_source_scalar")),
            BoundRequest::NoExplicitClaims,
            limits,
        )
        .unwrap()
        .build()
        .unwrap();
        assert_eq!(exact_stage.accounting().combined, peak.combined);
        limits.combined -= 1;
        let prep = Preparation::begin(
            inputs(textual("textual_source_scalar")),
            BoundRequest::NoExplicitClaims,
            limits,
        )
        .unwrap();
        let baseline = prep.accounting().live;
        let failure = prep.build().unwrap_err();
        assert!(matches!(failure.error, Error::Limit { resource: 7, .. }));
        assert_eq!(failure.preparation.accounting().live, baseline);
    });
}
