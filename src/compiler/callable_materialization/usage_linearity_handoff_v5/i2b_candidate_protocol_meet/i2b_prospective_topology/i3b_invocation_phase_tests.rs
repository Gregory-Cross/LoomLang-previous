use super::*;

fn blocked_argument() -> PrivateCallableMaterializedV5CandidateV1 {
    let (mut module, ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
    let owner = ordinals[0].0;
    let input = module.definitions[owner].root;
    let signature = module.node_semantic_signatures[input].clone();
    let root = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: owner,
            args: input,
        },
        SourceAnchor::Synthetic,
    );
    module.node_semantic_signatures[root] = signature;
    module.graph.application_argument_counts[root] = Some(1);
    module.definitions[owner].root = root;
    module.callable_topology = None;
    fixture(module, ordinals)
}

#[test]
fn i3d67_invocation_phase_follows_arguments_not_whole_call_entry() {
    stack512(|| {
        let resolved = resolve(blocked_argument());
        let mut identities = Vec::new();
        for reverse in [false, true] {
            let scope = Scope::new(Limits::default()).unwrap();
            let overlay = construct(&scope, &resolved, reverse).unwrap();
            let root = &overlay.definitions[0].rows[0];
            assert!(root.fact.may_execute);
            assert_eq!(
                root.invocation,
                Some(Fact {
                    may_execute: false,
                    may_continue: false
                })
            );
            let row = &resolved.predecessor.definitions[0].records[0];
            assert_eq!(row.children.len(), 1);
            let input = &overlay.definitions[0].rows[row.children[0].record];
            assert_eq!(
                input.invocation,
                Some(Fact {
                    may_execute: true,
                    may_continue: false
                })
            );
            identities.push(
                identity(&scope, &resolved, &overlay)
                    .unwrap()
                    .bytes
                    .to_vec(),
            );
        }
        assert_eq!(identities[0], identities[1]);
        let endpoint = resolve(textual("forward_call")).refine().unwrap();
        let phases: Vec<_> = endpoint
            .overlay
            .definitions
            .iter()
            .flat_map(|d| d.rows.iter())
            .filter_map(|r| r.invocation)
            .collect();
        assert!(!phases.is_empty());
        assert!(phases.iter().all(|p| p.may_execute && p.may_continue));
    });
}

#[test]
fn i3d67_invocation_phase_coordinate_allowances_use_source_census() {
    stack512(|| {
        let resolved = resolve(blocked_argument());
        let rows: usize = resolved
            .predecessor
            .definitions
            .iter()
            .map(|d| d.records.len())
            .sum();
        let calls = resolved
            .predecessor
            .definitions
            .iter()
            .flat_map(|d| d.records.iter())
            .filter(|r| matches!(r.kind, plan::Kind::Call(_)))
            .count();
        assert_eq!(calls, 2);
        assert!(
            resolved
                .predecessor
                .definitions
                .iter()
                .flat_map(|d| d.records.iter())
                .all(|r| control::kind(r).is_none())
        );
        // This fixture has no control outcomes: one row and one post-input
        // coordinate per call, enumerated independently of meter emissions.
        let coordinates = rows + calls;
        let predecessors: usize = resolved
            .predecessor
            .definitions
            .iter()
            .flat_map(|d| d.records.iter())
            .map(|r| r.children.len())
            .sum::<usize>()
            + calls;
        assert_eq!(predecessors, 3);
        for reverse in [false, true] {
            for (resource, expected) in [
                (R::CoordinateInventory, coordinates),
                (R::EndpointCoordinates, coordinates),
                (R::PredecessorEdges, predecessors),
            ] {
                for limit in [expected, expected - 1] {
                    let scope = Scope::new(Limits::default()).unwrap();
                    let prior = scope.snapshot();
                    let mut meter = Meter::with_limit(resource, limit);
                    let result = construct_metered(&scope, &resolved, reverse, &mut meter);
                    if limit == expected {
                        let overlay = result.unwrap();
                        assert_eq!(meter.counts[resource as usize], expected);
                        drop(overlay);
                    } else {
                        assert_eq!(
                            result.unwrap_err(),
                            Error::EndpointLimit { resource, limit }
                        );
                        assert!(meter.counts[R::AggregateWork as usize] > 0);
                    }
                    assert_eq!(scope.snapshot().live, prior.live);
                }
            }
        }
        let candidate = blocked_argument();
        let custody = Custody::take(&candidate);
        let resolved = resolve(candidate);
        let before = resolved.accounting();
        let failure = resolved
            .refine_checked(|at| {
                if at == 1 {
                    Err(Error::Malformed("phase refusal"))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("phase refusal"));
        assert_eq!(failure.predecessor.accounting().live, before.live);
        assert!(failure.predecessor.accounting().combined > before.combined);
        custody.check(
            &failure
                .predecessor
                .into_ea2()
                .into_preparation()
                .into_inputs()
                .into_predecessor()
                .candidate,
        );
    });
}
