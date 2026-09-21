use super::super::super::super::tests::{
    DirectFixtureKind, current_closure_fixture, direct_fixture, iterate_direct_fixture,
    many_parallel_direct_fixture,
};
use super::*;
use crate::compiler::effect_preparation::SealedEa1LocalOperationalSemanticsAuthority;
use inputs::{Binding, CallAuthority, Inputs};

fn exercise(candidate: PrivateCallableMaterializedV5CandidateV1, label: &str) -> (usize, usize) {
    let before = Custody::take(&candidate);
    let prepared = prepare_private_i3a_v3(candidate, Limits::default()).unwrap();
    let source = prepared.source_binding.bytes.as_ptr();
    let envelope = prepared.envelope.bytes.as_ptr();
    let operational = prepared.operational.authority.bytes.as_ptr();
    // Existing sealed EA1 is used only in this test: the input adapter does not
    // claim to install a new EA stage or meter a future census/summary lifecycle.
    let ea1 = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
    ea1.validate_against_executable().unwrap();
    let inputs = Inputs::begin(prepared, Limits::default()).unwrap();
    let mut invocations = 0;
    let mut initializers = 0;
    let mut occurrences = 0;
    let mut calls = 0;
    let mut kinds = std::collections::BTreeSet::new();
    let mut iterations = 0;
    // Independent enumeration uses graph edges, not the new planner's order.
    let module = before.source.module();
    for (owner, definition) in module.definitions.iter() {
        let mut todo = vec![(definition.root, Vec::<u16>::new())];
        while let Some((node, path)) = todo.pop() {
            let input = inputs.occurrence(owner, &path).unwrap();
            assert_eq!(input.node, node);
            assert_eq!(input.value, &module.graph.nodes[node]);
            let facts = ea1.derive_local_facts(input.value).unwrap();
            input
                .plan
                .check_composition(node, facts.composition)
                .unwrap();
            match input.binding {
                Binding::Call {
                    behavior,
                    authority,
                } => {
                    calls += 1;
                    kinds.insert(behavior.kind);
                    assert_eq!(behavior.structural_path.as_ref(), path);
                    match authority {
                        CallAuthority::Invocation(protocol) => {
                            assert!(!protocol.semantic.canonical_bytes().is_empty());
                            invocations += 1;
                        }
                        CallAuthority::InitializerEntry => initializers += 1,
                        CallAuthority::ProtocolUse(relation) => {
                            assert!(!relation.semantic().canonical_bytes().is_empty())
                        }
                    }
                }
                Binding::Iteration { typed, behavior } => {
                    iterations += 1;
                    assert_eq!(behavior.occurrence_path.as_ref(), path);
                    assert_eq!(
                        typed.identity.canonical_bytes(),
                        behavior.source_identity.canonical_bytes()
                    );
                }
                Binding::Structural => (),
            }
            let mut edge = 0usize;
            module.graph.nodes[node].visit_children(|child| {
                let mut path = path.clone();
                path.push(u16::try_from(edge).unwrap());
                todo.push((child, path));
                edge += 1;
            });
            occurrences += 1;
        }
    }
    assert_eq!(calls, before.occurrences.len());
    assert_eq!(
        initializers,
        before
            .core
            .direct_authority
            .iter()
            .filter(|row| matches!(row, DirectAuthorityBundleV1::Initializer(_)))
            .count()
    );
    assert_eq!(iterations, before.iterations.len());
    let account = inputs.accounting();
    assert_eq!(account.live, METER_PAYLOAD);
    assert_eq!(
        account.peak, METER_PAYLOAD,
        "borrowed queries allocate no variable payload"
    );
    assert_eq!(account.work[0][WRITE], 0);
    let restored = inputs.into_predecessor();
    assert_eq!(source, restored.source_binding.bytes.as_ptr());
    assert_eq!(envelope, restored.envelope.bytes.as_ptr());
    assert_eq!(operational, restored.operational.authority.bytes.as_ptr());
    before.check(&restored.candidate);
    println!("EI55 {label}: kinds={kinds:?} iterations={iterations}");
    println!(
        "EI55 {label}: occurrences={occurrences} calls={calls} invocation={invocations} initializer={initializers} account={account:?}"
    );
    (invocations, initializers)
}

#[test]
fn i3b_inputs_existing_tail_current_traversal_and_iteration_fixtures() {
    stack512(|| {
        for (label, (module, ordinals)) in [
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
        let (mut module, owner, helper) = static_reference_origin_fixture();
        for (_, value) in module.graph.nodes.iter_mut() {
            if let MonoCatNode::CatPrimitive { primitive, .. } = value {
                if *primitive == crate::pcg::primitive::PrimitiveId::VectorMap {
                    *primitive = crate::pcg::primitive::PrimitiveId::OptionMap;
                }
            }
        }
        module.callable_topology = None;
        exercise(
            fixture(module, vec![(helper, 1), (owner, 2)]),
            "option-static-origin",
        );
    });
}

#[test]
fn i3b_inputs_call_join_exact_comparison_budget_and_late_denial() {
    stack512(|| {
        let (module, ordinals) = acyclic_direct_chain_fixture(2);
        let candidate = fixture(module, ordinals);
        let before = Custody::take(&candidate);
        assert_eq!(before.core.occurrences.len(), 1);
        assert_eq!(before.occurrences.len(), 1);
        assert_eq!(before.core.direct_authority.len(), 1);
        let row = &before.core.occurrences[0];
        assert!(row.structural_path.is_empty());
        let owner = row.source_definition;
        // Source-derived account: one owner comparison, typed→behavior join,
        // and the final typed→direct-input occurrence-identity comparison.
        let owners = 2 * row.source_owner.canonical_bytes().len() as u64;
        let occurrence = 2 * row.identity.canonical_bytes().len() as u64;
        let total = owners + 2 * occurrence;
        let mut limits = Limits::default();
        limits.work[0][COMPARE] = total;
        let prepared = prepare_private_i3a_v3(candidate, Limits::default()).unwrap();
        let inputs = Inputs::begin(prepared, limits).unwrap();
        assert!(matches!(
            inputs.occurrence(owner, &[]).unwrap().binding,
            Binding::Call {
                authority: CallAuthority::Invocation(_),
                ..
            }
        ));
        assert_eq!(inputs.accounting().work[0][COMPARE], total);
        let prepared = inputs.into_predecessor();
        limits.work[0][COMPARE] -= 1;
        let inputs = Inputs::begin(prepared, limits).unwrap();
        assert_eq!(
            inputs.occurrence(owner, &[]).unwrap_err(),
            Error::Limit {
                lane: Lane::A,
                resource: COMPARE,
                prior: owners + occurrence,
                amount: occurrence,
                limit: total - 1,
            }
        );
        assert_eq!(inputs.accounting().work[0][COMPARE], owners + occurrence);
        assert_eq!(inputs.accounting().live, METER_PAYLOAD);
        before.check(&inputs.into_predecessor().candidate);
    });
}

#[test]
fn i3b_inputs_real_predecessors_preserve_custody_and_entry_roles() {
    stack512(|| {
        exercise(
            fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            "empty",
        );
        for (label, (module, ordinals)) in [
            ("chain2", acyclic_direct_chain_fixture(2)),
            ("cycle2", cyclic_direct_fixture(2)),
            ("cycle4", cyclic_direct_fixture(4)),
        ] {
            let (invocations, initializers) = exercise(fixture(module, ordinals), label);
            assert!(invocations > 0);
            assert_eq!(initializers, 0);
        }
        for name in ["textual_source_scalar", "compose_order", "forward_call"] {
            exercise(textual(name), name);
        }
        let (mut module, owner, helper) = static_reference_origin_fixture();
        module.callable_topology = cyclic_direct_fixture(4).0.callable_topology.take();
        exercise(
            fixture(module, vec![(helper, 1), (owner, 2)]),
            "unrelated-restored-V4",
        );
    });
}

#[test]
fn i3b_inputs_real_initializer_application_does_not_become_invocation() {
    stack512(|| {
        // Keep the authority returned by real inference. The generic legacy
        // fixture converter is not the semantic producer for this EntryV1 case.
        let (source, ordinals, _, _) =
            super::super::super::super::tests::entry_v1_real_direct_source(1, false);
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        session.derivation_profile =
            super::super::super::dimension_acquisition::complete::SelectedProfile::entry();
        let (invocations, initializers) =
            exercise(commit(session), "real-inferred-initializer-call");
        assert_eq!(invocations, 0);
        assert_eq!(initializers, 1);
    });
}

#[test]
fn i3b_inputs_invalid_queries_and_failed_start_return_exact_predecessor() {
    stack512(|| {
        let candidate = textual("forward_call");
        let before = Custody::take(&candidate);
        let prepared = prepare_private_i3a_v3(candidate, Limits::default()).unwrap();
        let envelope = prepared.envelope.bytes.as_ptr();
        let mut denied = Limits::default();
        denied.live = METER_PAYLOAD - 1;
        let (prepared, error) = Inputs::begin(prepared, denied).unwrap_err();
        assert!(matches!(error, Error::Limit { resource: 8, .. }));
        assert_eq!(prepared.envelope.bytes.as_ptr(), envelope);
        before.check(&prepared.candidate);
        let inputs = Inputs::begin(prepared, Limits::default()).unwrap();
        assert!(matches!(
            inputs.occurrence(DefId::new(9999), &[]),
            Err(Error::Malformed("EA input owner"))
        ));
        let owner = before.source.module().definitions.iter().next().unwrap().0;
        assert!(matches!(
            inputs.occurrence(owner, &[u16::MAX]),
            Err(Error::Malformed("EA input structural edge"))
        ));
        let prefix = inputs.accounting();
        assert!(matches!(
            inputs.occurrence(owner, &[0; 64]),
            Err(Error::Malformed("EA input path depth"))
        ));
        assert_eq!(
            prefix,
            inputs.accounting(),
            "depth rejects before source/path reads"
        );
        inputs.occurrence(owner, &[]).unwrap();
        let restored = inputs.into_predecessor();
        before.check(&restored.candidate);
        assert_eq!(restored.envelope.bytes.as_ptr(), envelope);
    });
}

#[test]
fn i3b_inputs_shared_node_paths_remain_distinct() {
    stack512(|| {
        let (mut module, ordinals) = many_parallel_direct_fixture(2);
        let owner = ordinals[1].0;
        let root = module.definitions[owner].root;
        let MonoCatNode::CatFanout { left, right } = &mut module.graph.nodes[root] else {
            panic!("shared-call fixture");
        };
        *right = *left;
        module.callable_topology = None;
        exercise(fixture(module, ordinals), "shared-call");
    });
}

#[test]
fn i3b_inputs_exact_query_budget_and_one_under_keep_failed_precharge_atomic() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let before = Custody::take(&candidate);
        let owner = before.source.module().definitions.iter().next().unwrap().0;
        let owners = before.core.predecessor.shadow.owners.len() as u64;
        let key_reads = owners * std::mem::size_of::<DefId>() as u64;
        let definition_reads = std::mem::size_of::<crate::pcg::module::MonoCatDefinition>() as u64;
        let node_reads = std::mem::size_of::<MonoCatNode>() as u64;
        let mut limits = Limits::default();
        limits.work[0] = [
            key_reads + definition_reads + node_reads,
            0,
            0,
            4,
            owners + 3,
            0,
            1,
        ];
        limits.combined = limits.work[0].iter().sum();
        limits.live = METER_PAYLOAD;
        let prepared = prepare_private_i3a_v3(candidate, Limits::default()).unwrap();
        let inputs = Inputs::begin(prepared, limits).unwrap();
        let input = inputs.occurrence(owner, &[]).unwrap();
        assert!(matches!(input.binding, Binding::Structural));
        assert_eq!(inputs.accounting().work[0], limits.work[0]);
        let prepared = inputs.into_predecessor();
        limits.work[0][READ] -= 1;
        let inputs = Inputs::begin(prepared, limits).unwrap();
        assert_eq!(
            inputs.occurrence(owner, &[]).unwrap_err(),
            Error::Limit {
                lane: Lane::A,
                resource: READ,
                prior: key_reads + definition_reads,
                amount: node_reads,
                limit: key_reads + definition_reads + node_reads - 1,
            }
        );
        let reached = inputs.accounting();
        assert_eq!(reached.work[0][READ], key_reads + definition_reads);
        assert_eq!(reached.work[0][VISIT], 3);
        assert_eq!(reached.work[0][LOOKUP], owners + 2);
        // A retry in this invocation retains the completed prefix; there is no
        // query-wide rollback or silent meter reset after the final read denial.
        assert!(inputs.occurrence(owner, &[]).is_err());
        assert!(inputs.accounting().combined >= reached.combined);
        before.check(&inputs.into_predecessor().candidate);
    });
}
