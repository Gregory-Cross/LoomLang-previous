use super::*;
use crate::compiler::effect_resolution::recursive_tests;

fn ready_with_identity_length(length: usize, explicit: bool) -> Ea3eReadyOperationalProgram {
    // Synthetic V4 function identity: 42 fixed bytes plus the ASCII name.
    // Change the raw definition before materialization, never its sealed identity.
    let name = "r".repeat(length - 42);
    let (source, protocol) = recursive_tests::materialized_ea3d_open_invocation_named(Some(&name));
    let owner = source.module().entry_point.unwrap();
    assert_eq!(
        source
            .callable_topology()
            .canonical_definition_identity(owner)
            .unwrap()
            .canonical_bytes()
            .len(),
        length
    );
    let bound = OperationalSummary::total_and_observation_free();
    let outcome = recursive_tests::prepare_ea3d_outcome_with_bound(
        source,
        protocol,
        explicit.then_some(&bound),
    );
    let ready = super::super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap(),
    )
    .unwrap();
    assert_eq!(
        stable_definition_identities(&ready.propagation.base.source_binding.snapshot).unwrap()
            [&owner]
            .len(),
        length
    );
    ready
}

#[test]
fn ei76_root_lengths_keep_one_executable_invocation_in_all_three_consumers() {
    for length in [257, 258, 259, 513, 514, 515] {
        for explicit in [false, true] {
            let ready = ready_with_identity_length(length, explicit);
            ready.propagation.validate_independent(true).unwrap();
            let authority = classify_invocation_execution_authority(&ready.propagation).unwrap();
            let selected = ready
                .propagation
                .topology
                .invocations
                .iter()
                .zip(authority)
                .filter(|(relation, _)| {
                    matches!(
                        relation.target,
                        InvocationTargetRelation::MaximalUnknown
                            | InvocationTargetRelation::OpenExplicit { .. }
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(selected.len(), 2);
            let structural = selected
                .iter()
                .find(|(relation, _)| relation.root_kind == ExpressionRootKind::Definition)
                .unwrap();
            let detached = selected
                .iter()
                .find(|(relation, _)| relation.root_kind == ExpressionRootKind::DetachedInvocation)
                .unwrap();
            assert_eq!(
                structural.1,
                InvocationExecutionAuthority::StructuralExecutable
            );
            assert_eq!(
                detached.1,
                InvocationExecutionAuthority::DetachedCoverageOnly
            );
            let (structural_id, path) =
                expression_anchor(&ready.propagation, structural.0.expression).unwrap();
            let (detached_id, _) =
                expression_anchor(&ready.propagation, detached.0.expression).unwrap();
            assert_eq!(
                structural_id, detached_id,
                "same expression, distinct occurrence authority"
            );
            let mut old_prefix = Vec::new();
            put_bytes(&mut old_prefix, EXPRESSION_ACCESS_DOMAIN).unwrap();
            old_prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
            old_prefix.push(0x02);
            assert_eq!(path.starts_with(&old_prefix), length % 256 == 2);
            let expected = ready.propagation.topology.coordinates[structural.0.invocation.index()]
                .stable
                .clone();
            // EA-3E-C must retain exactly the structural use when there is a bound.
            assert_eq!(ready.bound_uses.records.len(), usize::from(explicit));
            if explicit {
                assert_eq!(ready.bound_uses.records[0].stable_coordinate, expected);
            }
            let a = prepare_ea4a(ready, Ea4aBudgets::default(), None).unwrap();
            // EA-4-A must not invent an extra maximal-unknown observation.
            assert_eq!(
                a.disposition_inventory.maximal_unknown.len(),
                usize::from(!explicit)
            );
            if !explicit {
                assert_eq!(
                    a.disposition_inventory.maximal_unknown[0].stable_coordinate,
                    expected
                );
            }
            let b = prepare_ea4b(a, Ea4bBudgets::default(), None).unwrap();
            let expected_kind = if explicit {
                CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal
            } else {
                CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal
            };
            assert_eq!(
                b.graph
                    .semantic_edges
                    .iter()
                    .filter(|edge| edge.kind == expected_kind)
                    .count(),
                1
            );
            println!(
                "EI76_CONSUMERS identity_length={length} explicit={explicit} structural=1 detached_coverage=1 terminal_edges=1"
            );
        }
    }
}

#[test]
fn ei76_occurrence_root_substitution_is_rejected_by_independent_topology() {
    for swap in [false, true] {
        let mut ready = ready_with_identity_length(258, false);
        ready.propagation.validate_independent(true).unwrap();
        let topology = &mut ready.propagation.topology;
        let structural = topology
            .invocations
            .iter()
            .position(|relation| {
                relation.target == InvocationTargetRelation::MaximalUnknown
                    && relation.root_kind == ExpressionRootKind::Definition
            })
            .unwrap();
        let detached = topology
            .invocations
            .iter()
            .position(|relation| {
                relation.target == InvocationTargetRelation::MaximalUnknown
                    && relation.root_kind == ExpressionRootKind::DetachedInvocation
            })
            .unwrap();
        let before = topology.clone();
        topology.invocations[structural].root_kind = ExpressionRootKind::DetachedInvocation;
        if swap {
            topology.invocations[detached].root_kind = ExpressionRootKind::Definition;
        }
        // Root provenance has no new wire tag. The old canonical authority and
        // exact coordinates alone cannot detect this private metadata corruption.
        assert_eq!(
            encode_topology_authority(
                &topology.coordinates,
                &topology.predecessors,
                &topology.sequences,
                &topology.choices,
                &topology.invocations,
                &topology.controls,
                &topology.definitions
            )
            .unwrap(),
            before.canonical_bytes
        );
        assert_eq!(topology.coordinates, before.coordinates);
        assert_eq!(
            ready.propagation.validate_independent(true),
            Err(EndpointPropagationError::TopologyReconstructionMismatch)
        );
        println!("EI76_CORRUPTION swap={swap} rejection=TopologyReconstructionMismatch");
    }
}
