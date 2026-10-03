use super::super::super::super::super::super::super::tests::{Custody, fixture, stack512, textual};
use super::super::super::tests::{nontrivial_chain, resolve};
use super::*;

fn recover(endpoint: Endpoint) -> PrivateCallableMaterializedV5CandidateV1 {
    endpoint
        .into_resolved()
        .into_ea2()
        .into_preparation()
        .into_inputs()
        .into_predecessor()
        .candidate
}

#[test]
fn i3c_ea4a_owning_empty_and_known_call_routes_preserve_exact_source() {
    stack512(|| {
        for candidate in [
            fixture(
                MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                vec![],
            ),
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
        ] {
            let custody = Custody::take(&candidate);
            let endpoint = resolve(candidate).refine().unwrap();
            let endpoint_bytes = endpoint.identity.bytes.to_vec();
            let construction_work = (
                endpoint.overlay.construction_work,
                endpoint.independent_construction_work,
            );
            // The unmodified disposition/transaction builders supply the same
            // semantic bytes before entry; entry accounting is not an identity input.
            let expected_transaction = {
                let s = endpoint
                    .predecessor
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap()
                    .independent();
                let core = derive(
                    &s,
                    &endpoint,
                    true,
                    &mut Budget::new(Ea4aBudgets::default()).unwrap(),
                )
                .unwrap();
                let expected = transaction_identity(&s, &endpoint, &core).unwrap();
                (expected.domain, expected.bytes.to_vec(), expected.digest)
            };
            let prior = endpoint.accounting();
            let session = endpoint.begin_finalization().unwrap();
            assert_eq!(session.predecessor.identity.bytes.as_ref(), endpoint_bytes);
            assert_eq!(
                (
                    session.identity.domain,
                    session.identity.bytes.to_vec(),
                    session.identity.digest
                ),
                expected_transaction
            );
            assert_eq!(
                (
                    session.predecessor.overlay.construction_work,
                    session.predecessor.independent_construction_work
                ),
                construction_work
            );
            assert!(session.core.maximal_unknown.is_empty());
            assert_eq!(
                session.core.calls,
                session
                    .predecessor
                    .predecessor
                    .predecessor
                    .preparation
                    .inputs
                    .predecessor
                    .candidate
                    .behavior_witness
                    .occurrences
                    .len()
            );
            assert!(session.identity.bytes.starts_with(TRANSACTION));
            assert!(!session.identity.bytes.starts_with(super::super::STAGE));
            let budget = session.predecessor.finalization_budget.as_ref().unwrap();
            for lane in 0..2 {
                assert_eq!(
                    budget.counts[lane][Resource::OriginPolicyRecords.index()],
                    5
                );
                assert_eq!(
                    budget.counts[lane][Resource::ProducerCensusRecords.index()],
                    5
                );
                assert_eq!(
                    budget.counts[lane][Resource::DeclarationsVisited.index()],
                    0
                );
                assert_eq!(budget.counts[lane][Resource::UsesVisited.index()], 0);
            }
            assert!(session.predecessor.accounting().combined > prior.combined);
            let endpoint = session.into_endpoint();
            assert_eq!(endpoint.accounting().live, prior.live);
            custody.check(&recover(endpoint));
        }
    });
}

#[test]
fn i3c_ea4a_failure_checkpoints_recover_source_and_keep_spent_quotas() {
    stack512(|| {
        for stage in 0..4 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let endpoint = resolve(candidate).refine().unwrap();
            let prior = endpoint.accounting();
            let failure = endpoint
                .begin_finalization_checked(
                    Ea4aBudgets::default(),
                    |at| {
                        if at == stage {
                            Err(Error::Malformed("injected EA-4-A"))
                        } else {
                            Ok(())
                        }
                    },
                    |_| Ok(()),
                )
                .unwrap_err();
            assert_eq!(failure.error, Error::Malformed("injected EA-4-A"));
            assert_eq!(failure.predecessor.accounting().live, prior.live);
            assert!(failure.predecessor.accounting().combined > prior.combined);
            if stage > 0 {
                let spent = failure.predecessor.accounting().combined;
                let retry = failure.predecessor.begin_finalization().unwrap_err();
                assert!(matches!(
                    retry.error,
                    Error::FinalizationLimit {
                        resource: Resource::OriginPolicyRecords,
                        ..
                    }
                ));
                assert!(retry.predecessor.accounting().combined >= spent);
                custody.check(&recover(retry.predecessor));
            } else {
                custody.check(&recover(failure.predecessor));
            }
        }
    });
}

#[test]
fn i3c_ea4a_independent_reconstruction_rejects_rehashed_authority_and_population_drift() {
    stack512(|| {
        for kind in 0..3 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let endpoint = resolve(candidate).refine().unwrap();
            let failure = endpoint
                .begin_finalization_checked(
                    Ea4aBudgets::default(),
                    |_| Ok(()),
                    |core| {
                        if kind == 2 {
                            core.calls += 1;
                        } else {
                            let identity = if kind == 0 {
                                &mut core.registry
                            } else {
                                &mut core.inventory
                            };
                            let last = identity.bytes.len() - 1;
                            identity.bytes[last] ^= 1;
                            identity.digest = stable_digest(identity.domain, &identity.bytes);
                        }
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(matches!(failure.error, Error::Malformed(_)));
            custody.check(&recover(failure.predecessor));
        }
    });
}

#[test]
fn i3c_ea4a_rejects_poisoned_explicit_input_and_reencoded_missing_call() {
    stack512(|| {
        for poison in [true, false] {
            let endpoint = resolve(nontrivial_chain()).refine().unwrap();
            let mut endpoint = endpoint;
            if poison {
                endpoint
                    .predecessor
                    .predecessor
                    .preparation
                    .inputs
                    .rejected_explicit = true;
            } else {
                let ea2 = &mut endpoint.predecessor.predecessor;
                let row = ea2
                    .definitions
                    .iter_mut()
                    .flat_map(|d| d.records.iter_mut())
                    .find(|r| matches!(r.symbolic, Symbolic::Call { .. }))
                    .unwrap();
                row.symbolic = Symbolic::Structural;
                // Even rebuilding EA-3E's absent-use bytes cannot make a lost
                // source occurrence disappear from EA-4's independent census.
                let s = ea2.resolution_scope.as_ref().unwrap().clone();
                endpoint.overlay.uses =
                    applicability(&s, &endpoint.predecessor, false, &mut Meter::new()).unwrap();
                endpoint.identity = identity(&s, &endpoint.predecessor, &endpoint.overlay).unwrap();
            }
            assert!(matches!(
                endpoint.begin_finalization().unwrap_err().error,
                Error::Malformed(_)
            ));
        }
    });
}

#[test]
fn i3c_ea4a_registry_preserves_frozen_policy_and_separates_v5_producer_census() {
    let scope = Scope::new(Limits::default()).unwrap();
    let result = registry(&scope, &mut Budget::new(Ea4aBudgets::default()).unwrap()).unwrap();
    let mut expected = REGISTRY.to_vec();
    expected.extend_from_slice(&1u16.to_le_bytes());
    expected.extend_from_slice(&5u64.to_le_bytes());
    expected.extend_from_slice(&[
        1, 1, 0, 1, 1, 2, 2, 0, 2, 1, 3, 2, 0, 3, 1, 4, 3, 0, 4, 1, 5, 2, 0, 5, 1,
    ]);
    assert_eq!(result.bytes.as_ref(), expected);
    // Exhaustive origin enum conversion and V4 insertion-site drift controls
    // remain in the shared V4 EA-4-A tests; this is the V5 route's census.
    let preparation = include_str!("i3b_preparation.rs");
    assert!(preparation.contains("if inputs.rejected_explicit"));
    assert!(
        preparation
            .contains("BoundRequest::ExplicitClaimsSupplied => inputs.rejected_explicit = true,")
    );
    let dispatch = preparation
        .split("match request {")
        .nth(1)
        .unwrap()
        .split("if inputs.rejected_explicit")
        .next()
        .unwrap();
    assert!(!dispatch.contains("_ =>"));
}

#[test]
fn i3c_ea4a_actual_stage_exact_and_one_short_resource_limits() {
    stack512(|| {
        // Separately enumerate the installed fixed-width registry layout and
        // source rows; no emitted counter total supplies these expectations.
        for resource in [
            Resource::OriginPolicyRecords,
            Resource::ProducerCensusRecords,
            Resource::OriginRegistryCanonicalBytes,
            Resource::DeclarationUseRelationWork,
        ] {
            for exact in [true, false] {
                let endpoint = resolve(nontrivial_chain()).refine().unwrap();
                let required = match resource {
                    Resource::OriginPolicyRecords | Resource::ProducerCensusRecords => 5,
                    Resource::OriginRegistryCanonicalBytes => {
                        REGISTRY.len() + 2 + 8 + [5usize; 5].iter().sum::<usize>()
                    }
                    Resource::DeclarationUseRelationWork => endpoint
                        .predecessor
                        .predecessor
                        .definitions
                        .iter()
                        .map(|d| d.records.len())
                        .sum(),
                    _ => unreachable!(),
                };
                assert!(required > 0);
                let limits =
                    Ea4aBudgets::default().with_limit(resource, required - usize::from(!exact));
                let result = endpoint.begin_finalization_checked(limits, |_| Ok(()), |_| Ok(()));
                if exact {
                    assert!(result.is_ok(), "{resource:?}: {result:?}");
                } else {
                    assert_eq!(
                        result.unwrap_err().error,
                        Error::FinalizationLimit {
                            resource,
                            limit: required - 1
                        }
                    );
                }
            }
        }
    });
}

#[test]
fn i3c_ea4a_meter_all_resources_checked_overflow_and_no_quota_reset() {
    for resource in Resource::ALL {
        let scope = Scope::new(Limits::default()).unwrap();
        let mut budget = Budget::new(Ea4aBudgets::default()).unwrap();
        let limit = budget.limits.limit(resource);
        budget.counts[0][resource.index()] = limit - 1;
        budget.charge(&scope, resource, 1).unwrap();
        assert_eq!(
            budget.charge(&scope, resource, 1),
            Err(Error::FinalizationLimit { resource, limit })
        );
        budget.counts[0][resource.index()] = usize::MAX;
        assert_eq!(budget.charge(&scope, resource, 1), Err(Error::Overflow));
    }
    let larger = Ea4aBudgets::default().with_limit(Resource::OriginPolicyRecords, 6);
    assert!(matches!(Budget::new(larger), Err(Error::Policy)));
    stack512(|| {
        let endpoint = resolve(nontrivial_chain()).refine().unwrap();
        let failure = endpoint
            .begin_finalization_checked(
                Ea4aBudgets::default().with_limit(Resource::OriginPolicyRecords, 4),
                |_| Ok(()),
                |_| Ok(()),
            )
            .unwrap_err();
        let failure = failure.predecessor.begin_finalization().unwrap_err();
        assert_eq!(failure.error, Error::Policy);
    });
}

#[test]
fn i3c_ea4a_selected_c_v2_traversals_and_iterate_keep_full_owner() {
    use super::super::super::super::super::super::super::tests::commit;
    use super::super::tests::{iteration, traversal_source};
    stack512(|| {
        for option in [true, false] {
            let (module, ordinals) = traversal_source(option, true, false, false, false);
            let mut p = PrivateI2paConstructionSessionV1::fixture(
                super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module),
                ordinals.into_iter().collect(), I2paLimitsV1::default(), None);
            p.derivation_profile = p.derivation_profile.with_invocation_v2();
            let candidate = commit(p);
            assert_eq!(candidate.callable_source.core.candidate_edges.len(), 2);
            let custody = Custody::take(&candidate);
            let endpoint = resolve(candidate).refine().unwrap();
            let expected_calls = endpoint
                .predecessor
                .predecessor
                .preparation
                .inputs
                .predecessor
                .candidate
                .behavior_witness
                .occurrences
                .len();
            let session = endpoint.begin_finalization().unwrap();
            assert_eq!(session.core.calls, expected_calls);
            custody.check(&recover(session.into_endpoint()));
        }
        let candidate = iteration();
        let custody = Custody::take(&candidate);
        let session = resolve(candidate)
            .refine()
            .unwrap()
            .begin_finalization()
            .unwrap();
        custody.check(&recover(session.into_endpoint()));
    });
}

#[test]
fn i3c_ea4a_rejects_retained_endpoint_fact_outcome_and_child_identity_changes() {
    use super::super::tests::iteration;
    stack512(|| {
        // Both outer-identity modes matter: neither stale nor rehashed retained
        // facts may cross entry. Child metadata changes keep both byte strings.
        for (kind, rehash) in [
            (0, false),
            (0, true),
            (1, false),
            (1, true),
            (2, false),
            (3, false),
        ] {
            let candidate = iteration();
            let custody = Custody::take(&candidate);
            let mut endpoint = resolve(candidate).refine().unwrap();
            let scope = endpoint
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let original_outer = endpoint.identity.bytes.to_vec();
            let original_uses = endpoint.overlay.uses.bytes.to_vec();
            match kind {
                0 => {
                    endpoint.overlay.definitions[0].rows[0].fact.may_continue =
                        !endpoint.overlay.definitions[0].rows[0].fact.may_continue
                }
                1 => {
                    let row = endpoint
                        .overlay
                        .definitions
                        .iter_mut()
                        .flat_map(|d| d.rows.iter_mut())
                        .find(|r| !r.outcomes.is_empty())
                        .unwrap();
                    row.outcomes[0].fact.may_execute = !row.outcomes[0].fact.may_execute;
                }
                2 => {
                    let old = endpoint.overlay.uses.digest;
                    endpoint.overlay.uses.digest =
                        stable_digest(b"corrupt child digest", &original_uses);
                    assert_ne!(endpoint.overlay.uses.digest, old);
                }
                3 => endpoint.overlay.uses.domain = b"corrupt child domain",
                _ => unreachable!(),
            }
            if rehash {
                endpoint.identity =
                    identity(&scope, &endpoint.predecessor, &endpoint.overlay).unwrap();
                assert_ne!(endpoint.identity.bytes.as_ref(), original_outer);
            } else {
                assert_eq!(endpoint.identity.bytes.as_ref(), original_outer);
            }
            assert_eq!(endpoint.overlay.uses.bytes.as_ref(), original_uses);
            let retained = |e: &Endpoint| {
                (
                    e.overlay
                        .definitions
                        .iter()
                        .map(|d| {
                            d.rows
                                .iter()
                                .map(|r| (r.fact, r.outcomes.to_vec()))
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>(),
                    (
                        e.identity.domain,
                        e.identity.bytes.to_vec(),
                        e.identity.digest,
                    ),
                    (
                        e.overlay.uses.domain,
                        e.overlay.uses.bytes.to_vec(),
                        e.overlay.uses.digest,
                    ),
                    (e.overlay.construction_work, e.independent_construction_work),
                )
            };
            let supplied = retained(&endpoint);
            let prior = endpoint.accounting();
            let mut reached_entry = false;
            let failure = endpoint
                .begin_finalization_checked(
                    Ea4aBudgets::default(),
                    |_| {
                        reached_entry = true;
                        Ok(())
                    },
                    |_| Ok(()),
                )
                .unwrap_err();
            assert!(!reached_entry, "kind {kind}, rehash {rehash}");
            assert_eq!(
                failure.error,
                Error::Malformed(match kind {
                    0 | 1 => "V3 independent encoding",
                    2 => "V3 fingerprint",
                    3 => "V3 domain",
                    _ => unreachable!(),
                })
            );
            // Inspect the immediate returned Endpoint before consuming it to P.
            assert_eq!(retained(&failure.predecessor), supplied);
            let after = failure.predecessor.accounting();
            assert_eq!(after.live, prior.live);
            assert_eq!(after.work[0], prior.work[0]);
            assert!(after.combined > prior.combined);
            let spent = after.combined - prior.combined;
            let budget = failure.predecessor.finalization_budget.as_ref().unwrap();
            assert_eq!(budget.work, [spent, spent]);
            assert_eq!(budget.counts, [[0; 14]; 2]);
            custody.check(&recover(failure.predecessor));
        }
    });
}

#[test]
fn i3c_ea4a_entry_encoding_and_child_comparison_exact_and_one_short() {
    stack512(|| {
        let candidate = fixture(
            MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
            vec![],
        );
        let custody = Custody::take(&candidate);
        let endpoint = resolve(candidate).refine().unwrap();
        assert!(endpoint.overlay.definitions.is_empty());
        let scope = endpoint
            .predecessor
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .clone();
        let independent = scope.independent();
        // Enumerate the empty endpoint's actual canonical fields, buffer growth
        // copies, and prepaid drops, independently of emitted meter totals.
        let domain = endpoint.identity.domain.len();
        let mut fields = vec![
            domain,
            2,
            8,
            endpoint.predecessor.identity.bytes.len(),
            8,
            endpoint.overlay.profile.len(),
            8,
            endpoint.overlay.uses.bytes.len(),
        ];
        fields.extend([8; 17]); // sixteen readiness counts and zero definitions
        let (mut len, mut capacity, mut encode) = (0, 0, 0);
        for n in fields {
            if len + n > capacity {
                capacity = (capacity * 2).max(len + n);
                encode += 2 * len + 1; // relocation read/write, prepaid Vec drop
            }
            len += n;
            encode += 2 * n; // append read/write
        }
        assert_eq!(len, endpoint.identity.bytes.len());
        encode += domain + len; // digest input read
        let retained_work = encode + 2 * domain + 2 * len + 1;
        let child_work =
            2 * endpoint.overlay.uses.domain.len() + 2 * endpoint.overlay.uses.bytes.len() + 1;
        for child in [false, true] {
            let required = if child { child_work } else { retained_work };
            for resource in [
                Resource::AggregateWork,
                Resource::IndependentReconstructionWork,
            ] {
                for exact in [true, false] {
                    let limit = required - usize::from(!exact);
                    let remaining = if resource == Resource::AggregateWork {
                        [limit as u64, u64::MAX]
                    } else {
                        [u64::MAX, limit as u64]
                    };
                    let before = scope.snapshot();
                    let window = scope.finalization_window(remaining).unwrap();
                    let result = if child {
                        check::check_identity(
                            &independent,
                            &endpoint.overlay.uses,
                            &endpoint.overlay.uses,
                        )
                    } else {
                        let retained =
                            identity(&independent, &endpoint.predecessor, &endpoint.overlay)
                                .unwrap();
                        check::check_identity(&independent, &retained, &endpoint.identity)
                    };
                    if exact {
                        result.unwrap();
                    } else {
                        assert_eq!(result, Err(Error::FinalizationLimit { resource, limit }));
                    }
                    // One-short fails at the final scalar fingerprint comparison;
                    // domain and complete bytes have already been compared.
                    assert_eq!(window.finish(), [limit as u64; 2]);
                    let after = scope.snapshot();
                    assert_eq!(after.live, before.live);
                    assert_eq!(after.combined - before.combined, limit as u64);
                    assert_eq!(after.work[0], before.work[0]);
                }
            }
        }
        // Exercise the owning entry too: allow its complete semantic gate and
        // the new buffer's first allocation, then refuse its first byte append.
        // Empty gate = readiness comparison + profile lease, append and compare.
        let n = endpoint.overlay.profile.len();
        let gate = 2 * size_of::<Readiness>() + 3 * (8 * n) + 32 + 32 + 1 + 4 * n;
        let limit = gate + 1;
        let prior = endpoint.accounting();
        let mut reached_entry = false;
        let failure = endpoint
            .begin_finalization_checked(
                Ea4aBudgets::default().with_limit(Resource::IndependentReconstructionWork, limit),
                |_| {
                    reached_entry = true;
                    Ok(())
                },
                |_| Ok(()),
            )
            .unwrap_err();
        assert!(!reached_entry);
        assert_eq!(
            failure.error,
            Error::FinalizationLimit {
                resource: Resource::IndependentReconstructionWork,
                limit,
            }
        );
        assert_eq!(
            failure.predecessor.accounting().combined - prior.combined,
            limit as u64
        );
        assert_eq!(failure.predecessor.accounting().live, prior.live);
        assert_eq!(
            failure
                .predecessor
                .finalization_budget
                .as_ref()
                .unwrap()
                .work,
            [limit as u64; 2]
        );
        custody.check(&recover(failure.predecessor));
    });
}

#[test]
fn i3c_ea4a_work_window_precharges_combined_lanes_and_independent_bytes() {
    // Independent arithmetic expectations describe the named reads/writes,
    // not a total emitted by the meter under test.
    for exact in [true, false] {
        let s = Scope::new(Limits::default()).unwrap();
        let limit = 13 - u64::from(!exact);
        let window = s.finalization_window([limit, 7]).unwrap();
        s.charge(READ, 6).unwrap();
        let result = s.independent().charge(WRITE, 7);
        if exact {
            result.unwrap();
            assert_eq!(window.finish(), [13, 7]);
        } else {
            assert_eq!(
                result,
                Err(Error::FinalizationLimit {
                    resource: Resource::AggregateWork,
                    limit: 12
                })
            );
            assert_eq!(window.finish(), [6, 0]);
        }
    }
    for resource in [READ, WRITE, COMPARE, VISIT, LOOKUP, GRAPH, CLEANUP] {
        let s = Scope::new(Limits::default()).unwrap();
        let window = s.finalization_window([100, 6]).unwrap();
        assert_eq!(
            s.independent().charge(resource, 7),
            Err(Error::FinalizationLimit {
                resource: Resource::IndependentReconstructionWork,
                limit: 6
            })
        );
        assert_eq!(window.finish(), [0, 0]);
        // A refused reservation changes neither the underlying work nor live
        // payload; the window is removed on finish, not a reset of that work.
        s.independent().charge(resource, 7).unwrap();
    }
}

#[test]
fn i3c_ea4a_blocked_open_source_tests_borrowed_record_only() {
    use super::super::super::super::super::super::super::super::source_eligibility::typed_open_for_i3c_record_test;
    let owner = neutral_native::nd::Owner::new().unwrap(); // parent allocation
    let handle = owner.handle();
    let worker_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        stack512(move || {
            handle.begin(1, &[0; 16]);
            let context = context::ContextGuard::install(handle.clone()); // first worker guard
            let source = typed_open_for_i3c_record_test();
            let PrivateI2paPrepareResultV1::Rejected(failure) =
                PrivateI2paConstructionSessionV1::entry(source)
                    .with_neutral(handle.clone())
                    .prepare()
            else {
                panic!("Open must remain blocked before P commit");
            };
            assert_eq!(failure.stage, I2paFailureStageV1::EligibilityValidation);
            assert_eq!(failure.error, I2paErrorV1::BlockedSource);
            let blocked = failure.blocked.as_ref().unwrap();
            assert_eq!(blocked.core.open_dependencies.len(), 1);
            assert!(handle.finish_p_expected_blocked(failure.stage as u64));
            assert!(context.begin_ea(2));
            let open = &blocked.core.open_dependencies[0];
            let operation = context::operation(1, Site::ScopeNew as u64);
            let s = Scope::new(Limits::default()).unwrap();
            operation.finish(false);

            let operation = context::operation(2, Site::BudgetNew as u64);
            let (mut budget_marker, mut budget) = Budget::diagnostic_new(
                Ea4aBudgets::default().with_limit(Resource::MaximalUnknownObservations, 1),
                1,
            )
            .unwrap();
            operation.finish(false);
            let operation = context::operation(3, Site::UnknownRecord as u64);
            budget_marker.select();
            let identity = unknown_record(
                &s,
                &mut budget,
                open.source_owner.canonical_bytes(),
                open.occurrence.canonical_bytes(),
                open.semantic_protocol.canonical_bytes(),
            )
            .unwrap();
            let mut expected = UNKNOWN.to_vec();
            expected.extend_from_slice(&1u16.to_le_bytes());
            for bytes in [
                open.source_owner.canonical_bytes(),
                open.occurrence.canonical_bytes(),
                open.semantic_protocol.canonical_bytes(),
            ] {
                expected.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
                expected.extend_from_slice(bytes);
            }
            assert_eq!(identity.bytes.as_ref(), expected);
            operation.finish(false);
            let before = s.snapshot();
            let operation = context::operation(4, Site::UnknownRecord as u64);
            budget_marker.select();
            let result = unknown_record(
                &s,
                &mut budget,
                open.source_owner.canonical_bytes(),
                open.occurrence.canonical_bytes(),
                open.semantic_protocol.canonical_bytes(),
            );
            assert!(matches!(
                result,
                Err(Error::FinalizationLimit {
                    resource: Resource::MaximalUnknownObservations,
                    limit: 1
                })
            ));
            assert_eq!(s.snapshot(), before); // refused before record allocation
            let error = result.unwrap_err();
            operation.handle_expected(
                Site::BudgetLimit as u64,
                neutral_native::classify(&error),
                true,
            );
            budget_marker.final_snapshot(&budget.diagnostic_values(), Site::BudgetFinal as u64);

            let operation = context::operation(5, Site::BudgetNew as u64);
            let (mut one_short_marker, mut one_short) = Budget::diagnostic_new(
                Ea4aBudgets::default().with_limit(Resource::MaximalUnknownObservations, 0),
                2,
            )
            .unwrap();
            operation.finish(false);
            let operation = context::operation(6, Site::UnknownRecord as u64);
            one_short_marker.select();
            let result = unknown_record(
                &s,
                &mut one_short,
                open.source_owner.canonical_bytes(),
                open.occurrence.canonical_bytes(),
                open.semantic_protocol.canonical_bytes(),
            );
            assert!(matches!(
                result,
                Err(Error::FinalizationLimit {
                    resource: Resource::MaximalUnknownObservations,
                    limit: 0
                })
            ));
            let error = result.unwrap_err();
            operation.handle_expected(
                Site::BudgetLimit as u64,
                neutral_native::classify(&error),
                true,
            );
            one_short_marker
                .final_snapshot(&one_short.diagnostic_values(), Site::BudgetFinal as u64);
            // A different real occurrence is only a key-sensitivity control. It
            // is not asserted to be an admitted Open or a second Open source.
            let other = blocked
                .core
                .occurrences
                .iter()
                .find(|o| o.identity != open.occurrence)
                .unwrap();
            let operation = context::operation(7, Site::UnknownRecord as u64);
            let other_record = unknown_record_temporary(
                &s,
                &mut BudgetTemporary::new(Ea4aBudgets::default(), 3).unwrap(),
                open.source_owner.canonical_bytes(),
                other.identity.canonical_bytes(),
                open.semantic_protocol.canonical_bytes(),
            )
            .unwrap();
            assert_ne!(identity.bytes.as_ref(), other_record.bytes.as_ref());
            operation.finish(false);
            let operation = context::operation(8, Site::Zeros as u64);
            let mut seen = zeros(&s, 1).unwrap();
            operation.finish(false);
            let operation = context::operation(9, Site::Complete as u64);
            let result = complete(&s, &seen);
            assert!(result.is_err());
            let error = result.unwrap_err();
            operation.handle_expected(
                Site::IncompleteOccurrenceCensus as u64,
                neutral_native::classify(&error),
                true,
            );
            let operation = context::operation(10, Site::Mark as u64);
            mark(&s, &mut seen, 0).unwrap();
            operation.finish(false);
            let operation = context::operation(11, Site::Complete as u64);
            complete(&s, &seen).unwrap();
            operation.finish(false);
            let operation = context::operation(12, Site::Mark as u64);
            let result = mark(&s, &mut seen, 0);
            assert!(result.is_err());
            let error = result.unwrap_err();
            operation.handle_expected(
                Site::DuplicateOccurrence as u64,
                neutral_native::classify(&error),
                true,
            );
            // No Prepared candidate, Endpoint, or Session is fabricated here.
            let operation = context::operation(13, Site::BlockedOwnerAssertion as u64);
            assert!(failure.source.module().callable_topology.is_none());
            operation.finish(false);
        })
    }));
    let report = owner.report();
    // Parent-only serialization survives a native assertion/refusal; the same
    // panic is resumed after reporting. Worker stack and native result stay put.
    println!("ND16_NATIVE_REPORT {report:?}");
    if let Err(payload) = worker_result {
        std::panic::resume_unwind(payload);
    }
    assert_eq!(report.invalid, 0);
    assert_eq!(report.compiler[0], 0);
    let cells = report.slab.unwrap();
    assert_eq!(
        cells[neutral_native::nd::LIFECYCLE],
        neutral_native::nd::EA_CLOSED
    );
    assert_eq!(
        cells[neutral_native::nd::FT_COMPLETED],
        neutral_native::nd::FT_REQUIRED_MASK
    );
    assert_eq!(
        cells[neutral_native::nd::FT_SUCCEEDED],
        neutral_native::nd::FT_SUCCESS_MASK
    );
    assert_eq!(
        cells[neutral_native::nd::FT_EXPECTED_ERRORS],
        neutral_native::nd::FT_ERROR_MASK
    );
    assert_ne!(cells[neutral_native::nd::CONTEXT_FOOTER], 0);
}

#[test]
fn i3d67_invocation_phase_entry_rejects_retained_and_coherently_rehashed_drift() {
    stack512(|| {
        for rehash in [false, true] {
            let candidate = textual("forward_call");
            let custody = Custody::take(&candidate);
            let mut endpoint = resolve(candidate).refine().unwrap();
            let (d, r) = endpoint
                .overlay
                .definitions
                .iter()
                .enumerate()
                .find_map(|(d, def)| {
                    def.rows
                        .iter()
                        .position(|row| row.invocation.is_some())
                        .map(|r| (d, r))
                })
                .unwrap();
            let phase = endpoint.overlay.definitions[d].rows[r]
                .invocation
                .as_mut()
                .unwrap();
            phase.may_execute = !phase.may_execute;
            let altered = *phase;
            if rehash {
                let scope = endpoint
                    .predecessor
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap();
                endpoint.identity =
                    identity(scope, &endpoint.predecessor, &endpoint.overlay).unwrap();
            }
            let prior = endpoint.accounting();
            let mut entered = false;
            let failure = endpoint
                .begin_finalization_checked(
                    Ea4aBudgets::default(),
                    |_| {
                        entered = true;
                        Ok(())
                    },
                    |_| Ok(()),
                )
                .unwrap_err();
            assert!(
                !entered,
                "phase integrity must reject before checkpoint zero"
            );
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "{:?}",
                failure.error
            );
            assert_eq!(
                failure.predecessor.overlay.definitions[d].rows[r].invocation,
                Some(altered)
            );
            assert_eq!(failure.predecessor.accounting().live, prior.live);
            assert!(failure.predecessor.accounting().combined > prior.combined);
            custody.check(&recover(failure.predecessor));
        }
    });
}
