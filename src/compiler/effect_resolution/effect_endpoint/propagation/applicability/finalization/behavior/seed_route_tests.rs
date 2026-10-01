//! A prepared topology bound reached through EI65's additional control closure.
use super::*;
use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, ResourceObservation, SemanticEffectIdentity, Totality,
};
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession,
};

fn bound_with_control() -> (
    Ea3eReadyOperationalProgram,
    crate::compiler::effect_preparation::TopologyBoundOperationalBoundId,
    OperationalSummary,
) {
    let mut graph = MonoCatGraph::new();
    let opaque = graph.add_node(
        MonoCatNode::CatConstant("ei65.bound.callback".into()),
        SourceAnchor::Synthetic,
    );
    let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let invocation = graph.add_node(
        MonoCatNode::CatEval {
            closure: opaque,
            arguments: smallvec![argument],
        },
        SourceAnchor::Synthetic,
    );
    let step_local = graph.add_node(negation(true), SourceAnchor::Synthetic);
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
    let root = graph.add_node(
        MonoCatNode::CatCompose {
            inner: invocation,
            outer: iterate,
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
    let bound_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: state,
        codomain: state,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    declare(&mut module, owner, state, state);
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(bound_protocol));
    annotate(&mut module, opaque, state, callable);
    for node in [argument, invocation, step_local, iterate, root] {
        annotate(&mut module, node, state, state);
    }
    for node in [inr, step] {
        annotate(&mut module, node, state, sum);
    }

    // The unused channels have owned children, while the selected failure
    // expression is one independently known case.
    let contract = OperationalSummary {
        effects: SemanticEffectExpr::Seq(
            vec![
                SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
                SemanticEffectExpr::Event(SemanticEffectIdentity::ExternalInputRead),
            ]
            .into_boxed_slice(),
        ),
        failure: FailureAndTotalitySummary {
            totality: Totality::StatusPartial,
            ordered_failures: OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        },
        resources: ResourceObservationExpr::Seq(
            vec![
                ResourceObservationExpr::Observe(ResourceObservation::ResultPublication),
                ResourceObservationExpr::Observe(ResourceObservation::InitializedPrefixRollback),
            ]
            .into_boxed_slice(),
        ),
    };
    let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
    let canonical = source
        .callable_topology()
        .canonical_protocol_identity(bound_protocol)
        .unwrap()
        .clone();
    let mut preparation =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap();
    let bound = preparation
        .bounds_builder()
        .insert_declared_contract(bound_protocol, &canonical, &contract)
        .unwrap();
    let ea3d =
        crate::compiler::effect_resolution::resolve_ea3d_outcome(preparation.resolve().unwrap())
            .unwrap();
    let ea3e = crate::compiler::effect_resolution::resolve_ea3e(ea3d).unwrap();
    (ea3e, bound, contract)
}

#[test]
fn ei65_topology_bound_seed_enters_completed_control_and_fresh_checker() {
    let (ea3e, bound, contract) = bound_with_control();
    let snapshot = &ea3e.propagation.base.source_binding.snapshot;
    assert!(!snapshot.control_dependencies.is_empty());
    assert!(snapshot.resolved_expressions.iter().any(|(_, expression)| {
        matches!(
            expression,
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::TopologyBound(actual),
                ..
            } if *actual == bound
        )
    }));
    let retained =
        super::super::super::super::super::retained_bounds(&ea3e.propagation.base.source)
            .record(bound)
            .unwrap();
    assert_eq!(retained.contract().summary(), &contract);
    let contract_bytes = retained.contract().canonical_bytes().to_vec();

    // An actual Some result distinguishes this route from the early
    // control-free return. The checked step and bound case have separate origins.
    for reverse in [false, true] {
        let closure = control_failure::reconstruct(
            &ea3e,
            &mut Ea4bMeter::new(Ea4bBudgets::default()),
            reverse,
        )
        .unwrap()
        .expect("the Iterate dependency must enter the additional closure");
        let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
        assert_eq!(
            failure_index(
                &closure,
                BehaviorLocalAnchor::Callable(DefId::new(0)),
                &mut meter
            )
            .unwrap(),
            expected(
                &[
                    RecoverableFailureIdentity::IntegerOverflow,
                    RecoverableFailureIdentity::InvalidBounds
                ],
                false
            )
        );
        let control = ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .control_dependencies[0]
            .equation();
        assert_eq!(
            failure_index(&closure, BehaviorLocalAnchor::Control(control), &mut meter).unwrap(),
            expected(&[RecoverableFailureIdentity::IntegerOverflow], false),
        );
    }
    assert_eq!(
        ea3e.propagation.refined.definitions[0].may_failure,
        expected(
            &[
                RecoverableFailureIdentity::IntegerOverflow,
                RecoverableFailureIdentity::InvalidBounds,
            ],
            false,
        ),
    );

    // prepare_ea4b constructs twice; validate_ea4b_session independently
    // rebuilds from retained EA-3E source, including the fresh checker.
    let mut session = complete(ea3e);
    validate_ea4b_session(&session).unwrap();
    let retained_after = super::super::super::super::super::retained_bounds(
        &session.ea4a.ea3e.propagation.base.source,
    )
    .record(bound)
    .unwrap();
    assert_eq!(retained_after.contract().summary(), &contract);
    assert_eq!(
        retained_after.contract().canonical_bytes(),
        contract_bytes.as_slice(),
    );

    let control_vertex = session
        .graph
        .vertices
        .iter_mut()
        .find(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
        .unwrap();
    control_vertex.may_failure = expected(&[], false);
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch),
    );
}

#[test]
fn ei65_topology_bound_seed_lookup_charges_before_borrow_or_rejection() {
    let (ea3e, bound, contract) = bound_with_control();
    let source = &ea3e.propagation.base;
    let original = super::super::super::super::super::retained_bounds(&source.source)
        .record(bound)
        .unwrap()
        .contract()
        .canonical_bytes()
        .to_vec();
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let exact_budget = Ea4bBudgets::default().with_limit(resource, 2);
        let mut exact = Ea4bMeter::new(exact_budget);
        let borrowed =
            failure_closure::seed_acquisition::topology_bound(source, bound, &mut |amount| {
                exact.charge(Ea4bResource::ReconstructionWork, amount)
            })
            .unwrap();
        assert_eq!(borrowed, &contract.failure.ordered_failures);
        let retained = super::super::super::super::super::retained_bounds(&source.source)
            .record(bound)
            .unwrap();
        assert!(std::ptr::eq(
            borrowed,
            &retained.contract().summary().failure.ordered_failures
        ));
        assert_eq!(
            exact.usage.values.get(&Ea4bResource::ReconstructionWork),
            Some(&2),
        );
        assert_eq!(
            exact.usage.values.get(&Ea4bResource::AggregateWork),
            Some(&2)
        );

        let short_budget = Ea4bBudgets::default().with_limit(resource, 1);
        let mut short = Ea4bMeter::new(short_budget);
        let refused =
            failure_closure::seed_acquisition::topology_bound(source, bound, &mut |amount| {
                short.charge(Ea4bResource::ReconstructionWork, amount)
            })
            .unwrap_err();
        assert!(matches!(&refused, failure_closure::Error::Work(_)));
        assert_eq!(
            failure_error(refused),
            Ea4bError::BudgetExceeded {
                resource,
                budget: 1,
                attempted: 2,
            },
        );
        assert_eq!(
            short.usage.values.get(&Ea4bResource::ReconstructionWork),
            Some(&1),
        );
        assert_eq!(
            short.usage.values.get(&Ea4bResource::AggregateWork),
            Some(&1)
        );
        let mut retry = Ea4bMeter::new(exact_budget);
        assert_eq!(
            failure_closure::seed_acquisition::topology_bound(source, bound, &mut |amount| retry
                .charge(Ea4bResource::ReconstructionWork, amount),)
            .unwrap(),
            &contract.failure.ordered_failures,
        );

        // Reuse the valid ID against a distinct owner with no bound records.
        // The first lookup charge must remain spent; the second charge either
        // refuses as Work or allows the checked lookup to report Source.
        let absent = ea3e_identity();
        let missing_source = &absent.propagation.base;
        let mut absent_short = Ea4bMeter::new(short_budget);
        let refused = failure_closure::seed_acquisition::topology_bound(
            missing_source,
            bound,
            &mut |amount| absent_short.charge(Ea4bResource::ReconstructionWork, amount),
        )
        .unwrap_err();
        assert!(matches!(&refused, failure_closure::Error::Work(_)));
        assert_eq!(
            failure_error(refused),
            Ea4bError::BudgetExceeded {
                resource,
                budget: 1,
                attempted: 2,
            },
        );
        assert_eq!(
            absent_short
                .usage
                .values
                .get(&Ea4bResource::ReconstructionWork),
            Some(&1),
        );
        assert_eq!(
            absent_short.usage.values.get(&Ea4bResource::AggregateWork),
            Some(&1),
        );
        let mut absent_exact = Ea4bMeter::new(exact_budget);
        let mismatch = failure_closure::seed_acquisition::topology_bound(
            missing_source,
            bound,
            &mut |amount| absent_exact.charge(Ea4bResource::ReconstructionWork, amount),
        )
        .unwrap_err();
        assert!(matches!(&mismatch, failure_closure::Error::Source(_)));
        assert_eq!(failure_error(mismatch), Ea4bError::MayFailureIndexMismatch);
        assert_eq!(
            absent_exact
                .usage
                .values
                .get(&Ea4bResource::ReconstructionWork),
            Some(&2),
        );
        assert_eq!(
            absent_exact.usage.values.get(&Ea4bResource::AggregateWork),
            Some(&2),
        );
        assert_eq!(
            super::super::super::super::super::retained_bounds(&source.source)
                .record(bound)
                .unwrap()
                .contract()
                .canonical_bytes(),
            original.as_slice(),
        );
    }
}
