use super::*;
use crate::compiler::effect_resolution::effect_endpoint::propagation as source_propagation;

#[test]
fn ei65_control_complete_identity_comparison_has_independent_exact_allowance() {
    let left = [2, 5, 7];
    for right in [[2, 5, 7], [2, 5, 8]] {
        // Read all three bytes on both sides and perform one equality operation.
        let required = 3 + 3 + 1;
        for resource in [
            Ea4bResource::ReconstructionWork,
            Ea4bResource::AggregateWork,
        ] {
            let mut exact = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required));
            assert_eq!(
                control_failure::equal_bytes(&left, &right, &mut exact).unwrap(),
                left == right
            );
            assert_eq!(exact.aggregate(), required);
            let mut short =
                Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required - 1));
            assert!(
                matches!(control_failure::equal_bytes(&left, &right, &mut short),
                Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
            );
            assert!(short.usage.values.is_empty());
        }
    }
}

#[test]
fn ei65_control_dependency_reconstruction_rejects_foreign_or_inconsistent_source_links() {
    for mode in 0..7 {
        let mut ea3e = ea3e_control(PrimitiveId::OptionMap);
        // Private negative operand: this edited snapshot is never published or
        // passed off as valid EA-3E authority. Test the new resolver itself.
        let CurrentControlManifest::Traversal(traversal) = &mut ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .control_dependencies[0]
        else {
            panic!("closed traversal fixture")
        };
        match mode {
            0 => traversal.context.kind = ResolvedControlKind::Iterate,
            1 => traversal.context.occurrence.structural_path = vec![u16::MAX].into_boxed_slice(),
            2 => traversal.context.callback_component_path = vec![u16::MAX].into_boxed_slice(),
            _ => {
                let CurrentTraversalDisposition::Closed(arms) = &mut traversal.disposition else {
                    panic!("closed arms")
                };
                match mode {
                    3 => arms[0].ordinal = u32::MAX,
                    4 => arms[0].candidate_definition = DefId::new(u16::MAX as usize),
                    5 => {
                        arms[0].canonical_definition =
                            CanonicalDefinitionIdentity::new(vec![0xff].into_boxed_slice())
                    }
                    6 => {
                        traversal.context.equation =
                            ResolvedControlEquationId::new(u16::MAX as usize)
                    }
                    _ => unreachable!(),
                }
            }
        }
        assert!(
            matches!(
                control_failure::reconstruct(
                    &ea3e,
                    &mut Ea4bMeter::new(Ea4bBudgets::default()),
                    false
                ),
                Err(Ea4bError::MayFailureIndexMismatch)
            ),
            "mode={mode}"
        );
    }
    for mode in 0..3 {
        let mut ea3e = ea3e_iterate(false);
        let CurrentControlManifest::Iterate(iterate) = &mut ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .control_dependencies[0]
        else {
            panic!("Iterate fixture")
        };
        match mode {
            0 => iterate.step_occurrence.owner_definition = DefId::new(u16::MAX as usize),
            1 => iterate.relative_step_path = vec![u16::MAX].into_boxed_slice(),
            2 => {
                iterate.step_expression =
                    crate::compiler::effect_resolution::ResolvedOperationalExprId::new(
                        u16::MAX as usize,
                    )
            }
            _ => unreachable!(),
        }
        assert!(
            matches!(
                control_failure::reconstruct(
                    &ea3e,
                    &mut Ea4bMeter::new(Ea4bBudgets::default()),
                    true
                ),
                Err(Ea4bError::MayFailureIndexMismatch)
            ),
            "Iterate mode={mode}"
        );
    }
}

#[test]
fn ei65_control_scalar_edge_refusals_preserve_prior_work() {
    let source = PropagatedLocalAnchor::ControlEquation(ResolvedControlEquationId::new(0));
    let target = PropagatedLocalAnchor::Definition(DefId::new(0));
    let mut topology = ea3e_iterate(false).propagation.topology.clone();
    let template = topology.coordinates[0].clone();
    topology.coordinates = [source.clone(), target.clone()]
        .into_iter()
        .map(|local| {
            let mut coordinate = template.clone();
            coordinate.local = local;
            coordinate
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let anchors =
        failure_closure::CoordinateIndex::build(&topology, &mut |_| Ok::<_, ()>(())).unwrap();
    // Two scalar-bucket lookups, two candidate visits, and one retained pair.
    let required = 2 + 2 + 1;
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        for exact in [false, true] {
            let mut meter = Ea4bMeter::new(
                Ea4bBudgets::default().with_limit(resource, required - usize::from(!exact)),
            );
            let mut edges = Vec::new();
            let result = control_failure::push_edge(
                &anchors,
                &mut edges,
                source.clone(),
                target.clone(),
                &mut meter,
            );
            if exact {
                result.unwrap();
                assert_eq!(edges, [(0, 1)]);
                assert_eq!(meter.aggregate(), required);
                assert_eq!(
                    meter.usage.values[&Ea4bResource::ReconstructionWork],
                    required
                );
            } else {
                assert!(
                    matches!(result, Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
                );
                assert!(edges.is_empty());
                assert_eq!(meter.aggregate(), required - 1);
                // A refused first debit precedes even an invalid operand lookup.
                let mut invalid = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 0));
                assert!(matches!(control_failure::push_edge(&anchors, &mut edges,
                    PropagatedLocalAnchor::Definition(DefId::new(u16::MAX as usize)), target.clone(), &mut invalid),
                    Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource));
                assert!(invalid.usage.values.is_empty());
            }
        }
        let mut budgets = Ea4bBudgets::default();
        budgets.limits.fill(usize::MAX);
        let mut meter = Ea4bMeter::new(budgets);
        meter.usage.values.insert(resource, usize::MAX);
        let before = meter.usage.clone();
        let mut edges = Vec::new();
        assert!(
            matches!(control_failure::push_edge(&anchors, &mut edges, source.clone(), target.clone(), &mut meter),
            Err(Ea4bError::BudgetArithmeticOverflow(r)) if r == resource)
        );
        assert_eq!(meter.usage, before);
        assert!(edges.is_empty());
    }
    assert!(matches!(
        control_failure::sized_work(usize::MAX, 2, 0),
        Err(Ea4bError::BudgetArithmeticOverflow(
            Ea4bResource::ReconstructionWork
        ))
    ));
    assert!(matches!(
        control_failure::sized_work(usize::MAX, 1, 1),
        Err(Ea4bError::BudgetArithmeticOverflow(
            Ea4bResource::ReconstructionWork
        ))
    ));
}

#[test]
fn ei65_control_iterate_path_exact_and_one_short_cover_complete_encoding() {
    let ea3e = ea3e_iterate(false);
    let snapshot = &ea3e.propagation.base.source_binding.snapshot;
    let CurrentControlManifest::Iterate(iterate) = &snapshot.control_dependencies[0] else {
        panic!("Iterate fixture required")
    };
    let definitions =
        crate::compiler::effect_resolution::effect_endpoint::stable_definition_identities(snapshot)
            .unwrap();
    let expected = source_propagation::iterate_root_path(iterate, &definitions).unwrap();
    // Independently encoded output plus two actual map reads: size inspection
    // and encode_occurrence_coordinate's owner lookup. No event-total oracle.
    let required = expected.len() + 2;
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let mut exact = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required));
        assert_eq!(
            control_failure::step_access_path(iterate, &definitions, &mut exact).unwrap(),
            expected
        );
        assert_eq!(exact.aggregate(), required);
        let mut short = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required - 1));
        assert!(
            matches!(control_failure::step_access_path(iterate, &definitions, &mut short),
            Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
        );
        // The sizing lookup completed, but the encoder was not authorized.
        assert_eq!(short.aggregate(), 1);
        assert_eq!(short.usage.values[&Ea4bResource::ReconstructionWork], 1);
        let mut zero = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 0));
        assert!(
            matches!(control_failure::step_access_path(iterate, &BTreeMap::new(), &mut zero),
            Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
        );
        assert!(zero.usage.values.is_empty());
    }
}

#[test]
fn ei65_control_resource_refusal_preserves_source_for_retry() {
    let ea3e = ea3e_nested_iterate();
    let refined = ea3e.propagation.refined.clone();
    let facts = ea3e.propagation.facts.clone();
    let topology = ea3e.propagation.topology.clone();
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let mut denied = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, 0));
        assert!(
            matches!(control_failure::reconstruct(&ea3e, &mut denied, false),
            Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
        );
        assert!(denied.usage.values.is_empty());
        assert_eq!(ea3e.propagation.refined, refined);
        assert_eq!(ea3e.propagation.facts, facts);
        assert_eq!(ea3e.propagation.topology, topology);
        let mut retry = Ea4bMeter::new(Ea4bBudgets::default());
        assert!(
            control_failure::reconstruct(&ea3e, &mut retry, false)
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn ei65_control_definition_map_meters_copies_and_duplicate_comparisons() {
    let ea3e = ea3e_iterate(false);
    let mut snapshot = ea3e.propagation.base.source_binding.snapshot.clone();
    // Isolated map operands, not an admitted or published source snapshot.
    let first = snapshot.definition_summaries[0].clone();
    let mut summaries = vec![first.clone(), first];
    for (index, (_, summary)) in summaries.iter_mut().enumerate() {
        summary.definition = DefId::new(index);
        summary.identity =
            CanonicalDefinitionIdentity::new(vec![2, 5, 7 + index as u8].into_boxed_slice());
    }
    snapshot.definition_summaries = summaries.into_boxed_slice();
    snapshot.source_definition_identities = vec![Box::<[u8]>::default(); 2].into_boxed_slice();
    // Two summary visits/lookups; two read/write copies and insertions;
    // one prior-row visit, complete 3+3 byte comparison, and final count check.
    let first_entry = 2 + (3 + 3 + 1);
    let before_compare = first_entry + 2 + 1;
    let comparison = 3 + 3 + 1;
    let required = before_compare + comparison + (3 + 3 + 1) + 1;
    for resource in [
        Ea4bResource::ReconstructionWork,
        Ea4bResource::AggregateWork,
    ] {
        let mut exact = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required));
        let map = control_failure::definition_identities(&snapshot, &mut exact).unwrap();
        assert_eq!(map.len(), 2);
        assert_eq!(map[&DefId::new(0)].as_ref(), &[2, 5, 7]);
        assert_eq!(map[&DefId::new(1)].as_ref(), &[2, 5, 8]);
        assert_eq!(exact.aggregate(), required);
        let mut short = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, required - 1));
        assert!(
            matches!(control_failure::definition_identities(&snapshot, &mut short),
            Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
        );
        assert_eq!(short.aggregate(), required - 1);

        let mut duplicate = snapshot.clone();
        duplicate.definition_summaries[1].1.identity =
            duplicate.definition_summaries[0].1.identity.clone();
        let comparison_end = before_compare + comparison;
        let mut exact = Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, comparison_end));
        assert!(matches!(
            control_failure::definition_identities(&duplicate, &mut exact),
            Err(Ea4bError::MayFailureIndexMismatch)
        ));
        assert_eq!(exact.aggregate(), comparison_end);
        let mut short =
            Ea4bMeter::new(Ea4bBudgets::default().with_limit(resource, comparison_end - 1));
        assert!(
            matches!(control_failure::definition_identities(&duplicate, &mut short),
            Err(Ea4bError::BudgetExceeded { resource: r, .. }) if r == resource)
        );
        assert_eq!(short.aggregate(), before_compare);
    }
    let mut duplicate = snapshot.clone();
    duplicate.definition_summaries[1].1.definition = duplicate.definition_summaries[0].1.definition;
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    assert!(matches!(
        control_failure::definition_identities(&duplicate, &mut meter),
        Err(Ea4bError::MayFailureIndexMismatch)
    ));
    assert_eq!(meter.aggregate(), first_entry + 2);
    snapshot.source_definition_identities = Box::default();
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    assert!(matches!(
        control_failure::definition_identities(&snapshot, &mut meter),
        Err(Ea4bError::MayFailureIndexMismatch)
    ));
    assert_eq!(meter.aggregate(), required);
}
