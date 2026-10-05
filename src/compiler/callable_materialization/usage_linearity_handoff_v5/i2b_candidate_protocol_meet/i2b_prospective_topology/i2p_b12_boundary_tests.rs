//! Owning BC controls. Synthetic mutation probes never issue authenticated F.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests as fixtures;
use crate::compiler::source_entry_transport::TransportSeedKind;
use crate::pcg::ids::CallableEntrySignatureId;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn shadow(module: &MonoCatModule) -> ShadowCallableUsageAuthorityV1 {
    let owners = module
        .definitions
        .keys()
        .enumerate()
        .map(|(i, owner)| (owner, i as u32))
        .collect::<Vec<_>>();
    derive_shadow(module, &fixtures::sources(module, &owners)).unwrap()
}

// Independent source-form count walk, preserving path multiplicity.
// Weights are independent fixture inputs: no checked-catalogue/A-result oracle.
fn retained(module: &MonoCatModule, c: &[u64], k: &[u64]) -> Retained {
    assert_eq!(c.len(), module.definitions.len());
    assert_eq!(k.len(), module.definitions.len());
    let mut out = Retained {
        ord: vec![0; module.definitions.len()],
        trav: vec![0; module.definitions.len()],
        current: vec![0; module.definitions.len()],
        total: 0,
        seeds: vec![],
        seed_requested: 0,
        weights: Some(super::super::dimension_acquisition::b12::CheckedWeights {
            origin_catalogue: c.to_vec(),
            max_origin_list: k.to_vec(),
        }),
    };
    for (owner, definition) in module.definitions.iter() {
        let mut pending = vec![definition.root];
        while let Some(node) = pending.pop() {
            let value = &module.graph.nodes[node];
            match value {
                MonoCatNode::CatEval { closure, .. }
                    if !matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure) =>
                {
                    out.ord[owner.index()] += 1;
                    out.total += 1;
                }
                MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                    ..
                } => {
                    out.trav[owner.index()] += 1;
                    out.total += 1;
                }
                MonoCatNode::CatCurrentClosure => out.current[owner.index()] = 1,
                _ => {}
            }
            value.visit_children(|child| pending.push(child));
        }
    }
    out
}

fn products(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> (
    PrivateCandidateOriginReplayV1,
    PrivateOrdinaryOriginReplayV1,
) {
    (
        i2b_candidate_origin::derive_origin_replay(module, shadow).unwrap(),
        i2b_candidate_origin::derive_ordinary_origin_replay(module, shadow).unwrap(),
    )
}

#[test]
fn c3_boundary_local_current_open_and_empty_products() {
    let (module, _) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    assert!(!traversal.invocations.is_empty());
    check(
        retained(&module, &[0, 2], &[0, 2]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();

    let (module, _, helper) = fixtures::recursive_current_origin_fixture();
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    assert!(
        traversal
            .invocations
            .iter()
            .any(|row| row.owner_definition == helper)
    );
    let mut without_current = retained(&module, &[1, 1], &[1, 1]);
    without_current.current[helper.index()] = 0;
    assert!(matches!(
        check(
            without_current,
            &module,
            &authority,
            &traversal,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
    check(
        retained(&module, &[1, 1], &[1, 1]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();

    let (module, _) = fixtures::open_ordinary_indirect_origin_fixture();
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    assert!(matches!(
        ordinary.invocations[0].candidates,
        OriginAwareCandidateKnowledgeV1::Open
    ));
    check(
        retained(&module, &[0], &[0]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    let mut module = MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new());
    module.callable_topology = Some(build_topology(&module).unwrap());
    let authority = shadow(&module);
    let (empty_traversal, empty_ordinary) = products(&module, &authority);
    // Lawful empty populations still validate the new weight extents.
    for limit in [17, 16] {
        let (observer, spent) = allowance("C3 operation", limit);
        let result = check(
            retained(&module, &[], &[]),
            &module,
            &authority,
            &empty_traversal,
            &empty_ordinary,
            &observer,
        );
        if limit == 17 {
            result.unwrap();
            assert_eq!(spent.get(), 17);
        } else {
            assert_eq!(
                result,
                Err(I2paErrorV1::ResourceLimitExceeded {
                    resource: "C3 operation",
                    limit: 16,
                })
            );
            assert_eq!(spent.get(), 0);
        }
    }
    // Malformed prior populations retain their original error priority, even
    // with missing new weights and no Operation budget.
    let mut malformed = retained(&module, &[], &[]);
    malformed.total = 1;
    malformed.weights = None;
    let observer = AuthorityObservationV1::new(|_, _| {
        panic!("empty-population integrity check must precede observation")
    });
    assert!(matches!(
        check(
            malformed,
            &module,
            &authority,
            &empty_traversal,
            &empty_ordinary,
            &observer
        ),
        Err(I2paErrorV1::B12CountMismatch { mode: "empty", .. })
    ));
}

#[test]
fn c3_boundary_count_path_and_membership_mutations_refuse() {
    let (module, owner) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    let mut too_small = retained(&module, &[0, 2], &[0, 2]);
    assert!(too_small.trav[owner.index()] > 0);
    too_small.trav[owner.index()] -= 1;
    assert!(matches!(
        check(
            too_small,
            &module,
            &authority,
            &traversal,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::B12CountMismatch { .. })
    ));
    let mut too_large = retained(&module, &[0, 2], &[0, 2]);
    too_large.trav[owner.index()] += 1;
    assert!(matches!(
        check(
            too_large,
            &module,
            &authority,
            &traversal,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::B12CountMismatch {
            mode: "traversal completion",
            ..
        })
    ));
    let mut changed = traversal.clone();
    changed.invocations[0].structural_occurrence = Box::new([u16::MAX]);
    assert!(matches!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &changed,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::B12CountMismatch { .. })
    ));
    changed = traversal.clone();
    changed.invocations[0].callback_component_path = Box::new([1]);
    assert!(matches!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &changed,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::B12CountMismatch {
            mode: "traversal membership",
            ..
        })
    ));
}

#[test]
fn c3_boundary_produced_owner_and_arm_mismatches_refuse() {
    let (module, owner) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    let mut changed = traversal.clone();
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = &mut changed.invocations[0].candidates
    else {
        panic!("closed source fixture");
    };
    assert_ne!(arms[0].definition, owner);
    let CallableCandidateOriginV1::Construction {
        produced_definition,
        ..
    } = &mut arms[0].origins[0]
    else {
        panic!("construction producer");
    };
    *produced_definition = authority.owners.get(&owner).unwrap().clone();
    assert!(matches!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &changed,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
    let mut changed = traversal.clone();
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = &mut changed.invocations[0].candidates
    else {
        panic!("closed source fixture");
    };
    arms[0].definition = owner;
    assert!(matches!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &changed,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
}

#[test]
fn c3_boundary_missing_relation_and_owner_stop_at_owning_step() {
    let (module, _) = fixtures::occurrence_origin_fixture(0);
    let mut authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    let mut missing = authority.clone();
    missing.relations.constructions = Box::new([]);
    let visited_lookup = Rc::new(Cell::new(false));
    let flag = visited_lookup.clone();
    let owners_work = authority.owners.len() + 1;
    let observer = AuthorityObservationV1::new(move |work, amount| {
        if work == AuthorityWorkV1::Operation && amount == owners_work {
            flag.set(true);
        }
        Ok(())
    });
    // Isolate containment, so no path-walk debit can resemble a lookup debit.
    let record = &traversal.invocations[0];
    assert!(matches!(
        containment(
            &module,
            &missing,
            &retained(&module, &[0, 2], &[0, 2]),
            record.owner_definition,
            &record.candidates,
            &observer
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
    assert!(!visited_lookup.get());
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = &record.candidates else {
        panic!("closed source fixture");
    };
    let helper = arms[0].definition;
    assert!(authority.owners.remove(&helper).is_some());
    let lookup_work = authority.owners.len() + 1;
    let calls = Rc::new(RefCell::new(vec![]));
    let log = calls.clone();
    let observer = AuthorityObservationV1::new(move |work, amount| {
        log.borrow_mut().push((work, amount));
        Ok(())
    });
    assert!(matches!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &traversal,
            &ordinary,
            &observer
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
    assert_eq!(
        calls.borrow().last().copied(),
        Some((AuthorityWorkV1::Operation, lookup_work))
    );
}

#[test]
fn c3_boundary_transported_seed_protocol_and_removal_mutations() {
    let (module, _) = fixtures::occurrence_origin_fixture(0);
    let mut authority = shadow(&module);
    let (traversal, _) = products(&module, &authority);
    let record = &traversal.invocations[0];
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = &record.candidates else {
        panic!("closed source fixture");
    };
    let CallableCandidateOriginV1::Construction { construction, .. } = &arms[0].origins[0] else {
        panic!("construction producer");
    };
    // Private mutation harness isolates T: these altered shadow/census values
    // never pass source acquisition and never issue an authenticated product.
    let r = authority
        .relations
        .constructions
        .iter_mut()
        .find(|r| r.construction == *construction)
        .unwrap();
    r.path = Box::new([]);
    assert_eq!(r.kind, CallableConstructionKind::Curry);
    let destination = r.helper;
    assert_ne!(destination, r.owner);
    let transport = TransportSeedV1 {
        dest_owner: destination,
        key: r.node,
        key_kind: TransportSeedKind::Result,
        origin_owner: r.owner,
        origin_node: r.node,
        helper: r.helper,
        protocol: r.protocol_ref.local,
        entry: r.owner,
        stage: 0,
    };
    let mut census = retained(&module, &[0, 2], &[0, 2]);
    census.current[destination.index()] = 0;
    census.seeds = vec![transport];
    let knowledge = OriginAwareCandidateKnowledgeV1::Closed {
        arms: vec![arms[0].clone()].into_boxed_slice(),
    };
    // Each arm may contain several origins; isolate the one relation mutated.
    let OriginAwareCandidateKnowledgeV1::Closed { arms: mut selected } = knowledge else {
        unreachable!()
    };
    selected[0].origins = vec![selected[0].origins[0].clone()].into_boxed_slice();
    let knowledge = OriginAwareCandidateKnowledgeV1::Closed { arms: selected };
    containment(
        &module,
        &authority,
        &census,
        destination,
        &knowledge,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    census.seeds[0].protocol = CallableEntrySignatureId::new(census.seeds[0].protocol.index() + 1);
    assert!(matches!(
        containment(
            &module,
            &authority,
            &census,
            destination,
            &knowledge,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
    census.seeds.clear();
    assert!(matches!(
        containment(
            &module,
            &authority,
            &census,
            destination,
            &knowledge,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::ReservationUniverseViolation { .. })
    ));
}

fn allowance(resource: &'static str, limit: usize) -> (AuthorityObservationV1, Rc<Cell<usize>>) {
    let used = Rc::new(Cell::new(0));
    let spent = used.clone();
    (
        AuthorityObservationV1::new(move |work, amount| {
            let selected = (resource == "C3 canonical"
                && work == AuthorityWorkV1::CanonicalByteRead)
                || (resource == "C3 operation" && work == AuthorityWorkV1::Operation);
            if selected {
                if amount > limit - spent.get() {
                    return Err(
                        authority_observation::AuthorityObservationFailureV1::Limit {
                            resource,
                            limit,
                        },
                    );
                }
                spent.set(spent.get() + amount);
            }
            Ok(())
        }),
        used,
    )
}

// Whole-boundary allowance for occurrence_origin_fixture(0), derived from the
// fixed source populations and the boundary's per-operand prices. It never
// calls the boundary or production search/lookup helpers and never reads an
// emitted total; any shape drift fails here instead of selecting another price.
struct BoundaryCensus {
    operations: usize,
    canonical: usize,
    helper_width: usize,
}

fn boundary_census(
    module: &MonoCatModule,
    owner: DefId,
    authority: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
) -> BoundaryCensus {
    let definitions = module.definitions.len();
    assert_eq!(definitions, 2);
    assert_eq!(authority.owners.len(), 2);
    let helper = module.definitions.keys().find(|d| *d != owner).unwrap();
    // No ordinary invocation, current-closure contribution or transported seed.
    let source = retained(module, &[0, 2], &[0, 2]);
    assert_eq!(source.ord, vec![0; 2]);
    assert_eq!(source.current, vec![0; 2]);
    assert!(source.seeds.is_empty());
    assert_eq!(
        (
            source.trav[owner.index()],
            source.trav[helper.index()],
            source.total
        ),
        (3, 0, 3)
    );
    assert!(ordinary.invocations.is_empty());
    // Two local relations of equal canonical width, sorted for lower-bound search.
    let relations = &authority.relations.constructions;
    assert_eq!(relations.len(), 2);
    let width = relations[0].construction.canonical_bytes().len();
    assert!(
        relations[0].construction.canonical_bytes() < relations[1].construction.canonical_bytes()
    );
    for r in relations.iter() {
        assert_eq!((r.owner, r.helper), (owner, helper));
        assert_eq!(r.construction.canonical_bytes().len(), width);
    }
    let helper_identity = authority.owners.get(&helper).unwrap().canonical_bytes();
    let helper_width = helper_identity.len();
    assert!(width > 0 && helper_width > 0);
    let mut steps = 0;
    let mut origins = 0;
    let mut shape = vec![];
    for record in traversal.invocations.iter() {
        assert_eq!(record.owner_definition, owner);
        assert!(record.primitive == PrimitiveId::VectorMap);
        assert!(record.callback_component_path.as_ref() == [0]);
        let mut node = module.definitions.get(owner).unwrap().root;
        for ordinal in record.structural_occurrence.iter() {
            let value = &module.graph.nodes[node];
            assert!(matches!(
                value,
                MonoCatNode::CatCompose { .. } | MonoCatNode::CatFanout { .. }
            ));
            let mut children = vec![];
            value.visit_children(|child| children.push(child));
            assert_eq!(children.len(), 2);
            node = children[usize::from(*ordinal)];
            steps += 1;
        }
        assert!(matches!(
            module.graph.nodes[node],
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::VectorMap,
                ..
            }
        ));
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &record.candidates else {
            panic!("closed source fixture");
        };
        let mut multiplicity = 0;
        for arm in arms.iter() {
            assert_eq!(arm.definition, helper);
            for origin in arm.origins.iter() {
                let CallableCandidateOriginV1::Construction {
                    construction,
                    produced_definition,
                    ..
                } = origin
                else {
                    panic!("construction producer");
                };
                // Local-owner class: its one relation is owned by this owner.
                let matching = relations
                    .iter()
                    .filter(|r| r.construction.canonical_bytes() == construction.canonical_bytes())
                    .count();
                assert_eq!(matching, 1);
                assert_eq!(produced_definition.canonical_bytes(), helper_identity);
                multiplicity += 1;
            }
        }
        origins += multiplicity;
        shape.push((record.structural_occurrence.to_vec(), multiplicity));
    }
    shape.sort();
    assert_eq!(
        shape,
        vec![
            (vec![0, 0, 0], 1),
            (vec![0, 1, 0, 0], 1),
            (vec![0, 1, 1, 0], 2)
        ]
    );
    // Prices: record setup 2; a binary path step charges its two children plus
    // one; completion charges definitions twice; each origin makes two
    // lower-bound probes over two sorted relations, one owner lookup priced at
    // owners + 1, then the helper and local-owner checks.
    const SETUP: usize = 2;
    const BINARY_STEP: usize = 2 + 1;
    const PROBES: usize = 2;
    let lookup = authority.owners.len() + 1;
    let operations = traversal.invocations.len() * SETUP
        + steps * BINARY_STEP
        + (definitions + definitions)
        + origins * (PROBES + lookup + 1 + 1)
        // Extent/presence check, weight borrow, then one closed singleton arm
        // in each of the three independently enumerated traversal uses.
        + 17 + 1 + 3 * (2 + 1 + 15 + 5 + 1);
    assert_eq!(
        (traversal.invocations.len(), steps, origins, operations),
        (3, 11, 4, 161)
    );
    // C4 Slice 3: after completion and before containment, the traversal
    // product's uniqueness index (len 3; longest path m = 4, so w = 2): fold 3,
    // index 3, the reviewed sort bound, then (len - 1) * w comparisons. The
    // empty ordinary product pays nothing. No byte read is added.
    let longest = shape.iter().map(|(path, _)| path.len()).max().unwrap_or(0);
    let words = 1 + longest.div_ceil(4);
    let uniqueness = 3 + 3 + c4s3_sort_bound(3, words) + (3 - 1) * words;
    assert_eq!((longest, words, uniqueness), (4, 2, 442));
    let operations = operations + uniqueness;
    assert_eq!(operations, 603);
    // Two ordering precharges and one equality precharge at the equal
    // construction width, then the complete equal-length owner comparison.
    let canonical = origins * (PROBES * width + width + helper_width);
    BoundaryCensus {
        operations,
        canonical,
        helper_width,
    }
}

#[test]
fn c3_boundary_exact_and_one_short_debits_keep_observer_failure() {
    let (module, owner) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    let census = boundary_census(&module, owner, &authority, &traversal, &ordinary);
    // One short denies the final operand: the last weight-total operation unit,
    // or the last complete helper-owner comparison.
    for (resource, work, total, last) in [
        (
            "C3 canonical",
            AuthorityWorkV1::CanonicalByteRead,
            census.canonical,
            census.helper_width,
        ),
        (
            "C3 operation",
            AuthorityWorkV1::Operation,
            census.operations,
            1,
        ),
    ] {
        let (measure, measured) = allowance(resource, usize::MAX);
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &traversal,
            &ordinary,
            &measure,
        )
        .unwrap();
        assert_eq!(measured.get(), total);
        let (exact, spent) = allowance(resource, total);
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &traversal,
            &ordinary,
            &exact,
        )
        .unwrap();
        assert_eq!(spent.get(), total);
        assert_eq!(exact.failure(), None);
        let (short, spent) = allowance(resource, total - 1);
        let denied = Rc::new(Cell::new(None::<(AuthorityWorkV1, usize)>));
        let sink = denied.clone();
        let short = short.with_denied_authorization(move |kind, amount, _, _| {
            sink.set(Some((kind, amount)));
        });
        assert!(
            matches!(check(retained(&module, &[0, 2], &[0, 2]), &module, &authority, &traversal, &ordinary, &short), Err(I2paErrorV1::ResourceLimitExceeded { resource: actual, limit }) if actual == resource && limit == total - 1)
        );
        assert_eq!(
            short.failure(),
            Some(
                authority_observation::AuthorityObservationFailureV1::Limit {
                    resource,
                    limit: total - 1,
                }
            )
        );
        assert_eq!(denied.get(), Some((work, last)));
        assert_eq!(spent.get(), total - last);
    }
}

#[test]
fn c3_seed_lower_bound_empty_singleton_uneven_edges_misses_and_denials() {
    fn row(n: usize) -> TransportSeedV1 {
        TransportSeedV1 {
            dest_owner: DefId::new(n),
            key: MonoCatId::new(n),
            key_kind: TransportSeedKind::Result,
            origin_owner: DefId::new(0),
            origin_node: MonoCatId::new(0),
            helper: DefId::new(0),
            protocol: CallableEntrySignatureId::new(0),
            entry: DefId::new(0),
            stage: 0,
        }
    }
    for values in [
        vec![],
        vec![row(2)],
        vec![row(2), row(4), row(6)],
        vec![row(2), row(4), row(6), row(8), row(10)],
    ] {
        for target in 0..=12 {
            let key = (
                DefId::new(target),
                DefId::new(0),
                DefId::new(0),
                MonoCatId::new(0),
            );
            let (observer, spent) = allowance("C3 operation", usize::MAX);
            let result = seed(&values, key, &observer, DefId::new(0), 0, 0);
            assert_eq!(
                result.is_ok(),
                values.iter().any(|value| seed_prefix(value) == key)
            );
            let lambda = if values.is_empty() {
                0
            } else {
                (usize::BITS - values.len().leading_zeros()) as usize
            };
            assert!(spent.get() <= 5 * lambda + 4);
            if result.is_ok() {
                let total = spent.get();
                let (exact, _) = allowance("C3 operation", total);
                seed(&values, key, &exact, DefId::new(0), 0, 0).unwrap();
                let (short, _) = allowance("C3 operation", total - 1);
                assert!(matches!(
                    seed(&values, key, &short, DefId::new(0), 0, 0),
                    Err(I2paErrorV1::ResourceLimitExceeded { .. })
                ));
            }
        }
    }
}

#[test]
fn c3_relation_lower_bound_source_edges_misses_and_denials() {
    let (module, _) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let all = authority.relations.constructions.to_vec();
    assert!(all.len() >= 2);
    for extent in 0..=all.len() {
        let mut subset = authority.clone();
        subset.relations.constructions = all[..extent].to_vec().into_boxed_slice();
        for target in all.iter() {
            for resource in ["C3 operation", "C3 canonical"] {
                let (observer, spent) = allowance(resource, usize::MAX);
                let result = relation(
                    &subset,
                    &target.construction,
                    &observer,
                    DefId::new(0),
                    0,
                    0,
                );
                assert_eq!(
                    result.is_ok(),
                    subset
                        .relations
                        .constructions
                        .iter()
                        .any(|value| value.construction == target.construction)
                );
                if result.is_ok() {
                    let total = spent.get();
                    assert!(total > 0);
                    let (exact, _) = allowance(resource, total);
                    relation(&subset, &target.construction, &exact, DefId::new(0), 0, 0).unwrap();
                    let (short, _) = allowance(resource, total - 1);
                    assert!(matches!(
                        relation(&subset, &target.construction, &short, DefId::new(0), 0, 0),
                        Err(I2paErrorV1::ResourceLimitExceeded { .. })
                    ));
                }
            }
        }
    }
}

#[test]
fn c3_relation_lower_bound_uneven_below_between_above_and_work_bound() {
    let (module, _) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    // Canonical lookup probes deliberately remain private: these minted keys
    // do not represent source constructions and cannot issue authenticated F.
    let mut session = I1Session::new(I1Limits::default());
    let keys = (0u8..=12)
        .map(|value| StableCallableConstructionIdentityV5::mint(&mut session, vec![value]).unwrap())
        .collect::<Vec<_>>();
    for positions in [vec![], vec![2], vec![2, 4, 6], vec![2, 4, 6, 8, 10]] {
        let mut subset = authority.clone();
        subset.relations.constructions = positions
            .iter()
            .map(|index| {
                let mut r = authority.relations.constructions[0].clone();
                r.construction = keys[*index].clone();
                r
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let lambda = if positions.is_empty() {
            0
        } else {
            (usize::BITS - positions.len().leading_zeros()) as usize
        };
        for (target, key) in keys.iter().enumerate() {
            let (observer, spent) = allowance("C3 operation", usize::MAX);
            let result = relation(&subset, key, &observer, DefId::new(0), 0, 0);
            assert_eq!(result.is_ok(), positions.contains(&target));
            assert!(spent.get() <= lambda);
            if result.is_ok() {
                let total = spent.get();
                let (exact, _) = allowance("C3 operation", total);
                relation(&subset, key, &exact, DefId::new(0), 0, 0).unwrap();
                let (short, _) = allowance("C3 operation", total - 1);
                assert!(matches!(
                    relation(&subset, key, &short, DefId::new(0), 0, 0),
                    Err(I2paErrorV1::ResourceLimitExceeded { .. })
                ));
            }
        }
    }
}

#[test]
fn c4_boundary_lowered_weights_reject_at_distinct_checked_relations() {
    let (module, owner) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    check(
        retained(&module, &[0, 2], &[0, 2]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    // Source fixture contains two constructions of one helper. Exactly one
    // invocation combines those two origins; the other invocations select one.
    let combined = traversal
        .invocations
        .iter()
        .enumerate()
        .filter_map(|(i, row)| {
            let OriginAwareCandidateKnowledgeV1::Closed { arms } = &row.candidates else {
                panic!("closed traversal fixture")
            };
            assert_eq!(arms.len(), 1);
            (arms[0].origins.len() == 2).then_some((i, arms[0].ordinal))
        })
        .collect::<Vec<_>>();
    assert_eq!(combined.len(), 1);
    let (ordinal, arm) = combined[0];
    for (c, k, selector, expected_arm) in [
        ([0, 2], [0, 1], WeightField::ArmOrigins, Some(arm)),
        ([0, 1], [0, 2], WeightField::UseOrigins, None),
    ] {
        assert_eq!(
            check(
                retained(&module, &c, &k),
                &module,
                &authority,
                &traversal,
                &ordinary,
                &AuthorityObservationV1::disabled()
            ),
            Err(I2paErrorV1::B12WeightViolation {
                field: selector,
                owner: Some(owner),
                ordinary: false,
                use_ordinal: Some(ordinal),
                arm: expected_arm,
                expected: 1,
                actual: 2,
            })
        );
    }
    // These are boundary corruption controls, not alternate admitted sources.
    check(
        retained(&module, &[0, 2], &[0, 2]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
}

// C4 Slice 3 (C4-S3-PATCH-01), NOT RUN at delivery: the post-A uniqueness
// index of D-C4-6(b'). Debits come from ACCOUNT_R1 section 4, re-derived here
// rather than taken from the producer: fold len, index len, the reviewed sort
// bound len * (bits(len - 1) + 1) * (16 * w + 16) with w = 1 + ceil(m / 4),
// then (len - 1) * w adjacent comparisons. A product of fewer than two records
// pays nothing.

fn c4s3_sort_bound(len: usize, words: usize) -> usize {
    let levels = if len <= 1 {
        1
    } else {
        (usize::BITS - (len - 1).leading_zeros()) as usize + 1
    };
    len * levels * (16 * words.max(1) + 16)
}

#[derive(Default)]
struct C4s3Ledger {
    operations: Vec<usize>,
    denied: Option<usize>,
    after_refusal: usize,
}

/// Records Operation debits in order; `deny` refuses the debit at that index.
fn c4s3_ledger(deny: Option<usize>) -> (AuthorityObservationV1, Rc<RefCell<C4s3Ledger>>) {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    let trace = Rc::new(RefCell::new(C4s3Ledger::default()));
    let sink = trace.clone();
    let attempts = trace.clone();
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut t = sink.borrow_mut();
        if work == AuthorityWorkV1::Operation {
            if deny == Some(t.operations.len()) {
                t.denied = Some(amount);
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "C4-S3 uniqueness control",
                    limit: amount.saturating_sub(1),
                });
            }
            t.operations.push(amount);
        }
        Ok(())
    })
    .with_charge_attempt(move |_, _, failed| {
        if failed {
            attempts.borrow_mut().after_refusal += 1;
        }
    });
    (observer, trace)
}

#[test]
fn c4s3_u0_uniqueness_skips_short_products_and_prices_the_rest() {
    let owner = DefId::new(0);
    let other = DefId::new(1);
    let paths: [Vec<u16>; 3] = [vec![0, 0, 0], vec![0, 1, 0, 0], vec![0, 1, 1, 0, 2]];
    // U0-1 and U0-4: empty and singleton products allocate and charge nothing.
    for len in [0usize, 1] {
        let (observer, trace) = c4s3_ledger(None);
        assert_eq!(
            unique_coordinates(
                len,
                |index| (owner, paths[index].as_slice()),
                &observer,
                "ordinary uniqueness"
            ),
            Ok(())
        );
        assert!(trace.borrow().operations.is_empty());
    }
    // Three distinct coordinates; m = 5, so w = 1 + ceil(5 / 4) = 3.
    assert_eq!(c4s3_sort_bound(3, 3), 3 * 3 * 64);
    let (observer, trace) = c4s3_ledger(None);
    assert_eq!(
        unique_coordinates(
            3,
            |index| (owner, paths[index].as_slice()),
            &observer,
            "ordinary uniqueness"
        ),
        Ok(())
    );
    assert_eq!(trace.borrow().operations, vec![3, 3, 576, 6]);
    // The same path under two owners is two coordinates.
    let owners = [owner, other];
    let (observer, _) = c4s3_ledger(None);
    assert_eq!(
        unique_coordinates(
            2,
            |index| (owners[index], paths[0].as_slice()),
            &observer,
            "traversal uniqueness"
        ),
        Ok(())
    );
    // U0-5: a repeated (owner, path) after a valid prefix refuses after every
    // debit, naming the owner and the product. Here m = 4, so w = 2.
    let repeated = [0usize, 1, 0];
    let (observer, trace) = c4s3_ledger(None);
    assert_eq!(
        unique_coordinates(
            3,
            |index| (other, paths[repeated[index]].as_slice()),
            &observer,
            "ordinary uniqueness"
        ),
        Err(I2paErrorV1::B12CountMismatch {
            owner: Some(other),
            mode: "ordinary uniqueness",
        })
    );
    assert_eq!(
        trace.borrow().operations,
        vec![3, 3, c4s3_sort_bound(3, 2), 4]
    );
    // The two-record duplicate.
    let (observer, trace) = c4s3_ledger(None);
    assert_eq!(
        unique_coordinates(
            2,
            |_| (owner, paths[1].as_slice()),
            &observer,
            "traversal uniqueness"
        ),
        Err(I2paErrorV1::B12CountMismatch {
            owner: Some(owner),
            mode: "traversal uniqueness",
        })
    );
    assert_eq!(trace.borrow().operations, vec![2, 2, 192, 2]);
}

#[test]
fn c4s3_x16_uniqueness_debits_exact_and_one_short() {
    let owner = DefId::new(0);
    let paths: [Vec<u16>; 3] = [vec![2], vec![0, 1], vec![1]];
    // m = 2: w = 2. Fold 3, index 3, sort 432, comparisons 4.
    let expected = [3, 3, c4s3_sort_bound(3, 2), 4];
    assert_eq!(expected, [3, 3, 432, 4]);
    let (observer, trace) = c4s3_ledger(None);
    assert_eq!(
        unique_coordinates(
            3,
            |index| (owner, paths[index].as_slice()),
            &observer,
            "traversal uniqueness"
        ),
        Ok(())
    );
    assert_eq!(trace.borrow().operations, expected.to_vec());
    for index in 0..expected.len() {
        let (observer, trace) = c4s3_ledger(Some(index));
        let result = unique_coordinates(
            3,
            |position| (owner, paths[position].as_slice()),
            &observer,
            "traversal uniqueness",
        );
        assert!(
            matches!(result, Err(I2paErrorV1::ResourceLimitExceeded { .. })),
            "{index}: {result:?}"
        );
        let t = trace.borrow();
        assert_eq!(t.denied, Some(expected[index]));
        assert_eq!(t.operations, expected[..index].to_vec());
        assert_eq!(t.after_refusal, 0);
    }
}

#[test]
fn c4s3_t2_repeated_coordinate_refuses_after_completion_before_containment() {
    let (module, owner) = fixtures::occurrence_origin_fixture(0);
    let authority = shadow(&module);
    let (traversal, ordinary) = products(&module, &authority);
    assert_eq!(traversal.invocations.len(), 3);
    assert!(ordinary.invocations.is_empty());
    // Untampered: completion (2d = 4) is followed at once by traversal
    // uniqueness with m = 4 (w = 2): fold 3, index 3, sort, comparisons 4.
    let (observer, trace) = c4s3_ledger(None);
    check(
        retained(&module, &[0, 2], &[0, 2]),
        &module,
        &authority,
        &traversal,
        &ordinary,
        &observer,
    )
    .unwrap();
    let window = [4, 3, 3, c4s3_sort_bound(3, 2), 4];
    assert!(
        trace
            .borrow()
            .operations
            .windows(window.len())
            .any(|run| run == &window[..]),
        "uniqueness debits follow completion"
    );
    // One record repeats another's (owner, path) while the counts still
    // match: counts, membership and completion pass; uniqueness refuses.
    let mut changed = traversal.clone();
    changed.invocations[1] = changed.invocations[0].clone();
    assert_eq!(
        check(
            retained(&module, &[0, 2], &[0, 2]),
            &module,
            &authority,
            &changed,
            &ordinary,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2paErrorV1::B12CountMismatch {
            owner: Some(owner),
            mode: "traversal uniqueness",
        })
    );
}
