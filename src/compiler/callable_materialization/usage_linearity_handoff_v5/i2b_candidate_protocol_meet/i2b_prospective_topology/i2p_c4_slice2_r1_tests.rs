//! Bounded R1 controls: raw fixture entrances, not new textual admission.
use super::*;

#[derive(Default, Debug)]
struct Window {
    spent: usize,
    before: Option<usize>,
    after: Option<usize>,
    active: bool,
    window_spent: usize,
    denied: Option<usize>,
    after_refusal_attempts: usize,
}

fn window_observer(
    name: &'static str,
    limit: usize,
) -> (
    AuthorityObservationV1,
    std::rc::Rc<std::cell::RefCell<Window>>,
) {
    use cm::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    let trace = std::rc::Rc::new(std::cell::RefCell::new(Window::default()));
    let meter = trace.clone();
    let boundary = trace.clone();
    let attempts = trace.clone();
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        if kind != AuthorityWorkV1::Operation {
            return Ok(());
        }
        let mut t = meter.borrow_mut();
        if t.active {
            if t.window_spent + amount > limit {
                t.denied = Some(amount);
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "C4 R1 selected window",
                    limit,
                });
            }
            t.window_spent += amount;
        }
        t.spent += amount;
        Ok(())
    })
    .with_operation_boundary(move |label, after| {
        if label != name {
            return;
        }
        let mut t = boundary.borrow_mut();
        if !after && t.before.is_none() {
            t.before = Some(t.spent);
            t.active = true;
        }
        if after && t.active {
            t.after = Some(t.spent);
            t.active = false;
        }
    })
    .with_charge_attempt(move |_, _, failed| {
        if failed {
            attempts.borrow_mut().after_refusal_attempts += 1;
        }
    });
    (observer, trace)
}

fn sites(kind: u8, descending: bool) -> (MonoCatModule, DefId, [MonoCatId; 2]) {
    let mut m = MonoCatModule::new(MonoCatGraph::new());
    let id = m
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    let helper = add_def(
        &mut m,
        id,
        "target",
        if kind == 1 {
            DefinitionKind::Closure
        } else {
            DefinitionKind::Function
        },
    );
    let step = if kind == 2 {
        m.graph.add_node(MonoCatNode::CatInl, SourceAnchor::Unknown)
    } else {
        id
    };
    let mut nodes = Vec::new();
    for _ in 0..2 {
        let value = match kind {
            0 => MonoCatNode::CatApplyStatic {
                callee: helper,
                args: id,
            },
            1 => MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![],
            },
            2 => MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            _ => unreachable!(),
        };
        let n = m.graph.add_node(value, SourceAnchor::Unknown);
        if kind == 0 {
            m.graph.application_argument_counts[n] = Some(1);
        }
        nodes.push(n);
    }
    let order = if descending {
        [nodes[1], nodes[0]]
    } else {
        [nodes[0], nodes[1]]
    };
    let root = m.graph.add_node(
        MonoCatNode::CatFanout {
            left: order[0],
            right: order[1],
        },
        SourceAnchor::Unknown,
    );
    let owner = add_def(&mut m, root, "owner", DefinitionKind::Function);
    annotate(&mut m, if kind == 1 { &nodes } else { &[] });
    let scalar = m.callable_signatures.outputs_by_definition[helper].unwrap();
    let element = if kind == 1 {
        m.callable_signatures.objects.push(SemanticObject::Callable(
            m.callable_signatures.by_definition[helper].unwrap(),
        ))
    } else {
        scalar
    };
    let pair = m
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            element, element
        ]));
    let owner_protocol = m.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: pair,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: m.callable_signatures.pure_effects,
    });
    m.callable_signatures.by_definition[owner] = Some(owner_protocol);
    m.callable_signatures.outputs_by_definition[owner] = Some(pair);
    if kind == 2 {
        let sum = m
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![scalar, scalar]));
        m.node_semantic_signatures[step] = Some(SemanticMorphismSignature {
            source: scalar,
            target: sum,
        });
    }
    (m, owner, order)
}

fn permutations(kind: u8) {
    for descending in [false, true] {
        let (m, owner, expected) = sites(kind, descending);
        with_source(m, false, |acquired| {
            let topology = acquired.module.callable_topology.as_ref().unwrap();
            let actual: Vec<_> = match kind {
                0 => topology
                    .call_sites()
                    .values()
                    .filter(|s| s.owner_definition == owner)
                    .map(|s| s.node)
                    .collect(),
                1 => topology
                    .constructions()
                    .values()
                    .filter(|s| s.owner_definition == owner)
                    .map(|s| s.value_node)
                    .collect(),
                2 => topology
                    .iterations()
                    .values()
                    .filter(|s| s.owner_definition == owner)
                    .map(|s| s.node)
                    .collect(),
                _ => unreachable!(),
            };
            assert_eq!(
                actual, expected,
                "real V4 visit order must exercise the permutation"
            );
            let o = AuthorityObservationV1::disabled();
            let bounds = Bounds::query(acquired, &o).unwrap();
            for reverse in [false, true] {
                let native = scan(acquired, reverse, bounds, 2, &o, ALLOWANCE, 0).unwrap();
                terminal(
                    acquired,
                    &native,
                    reverse,
                    &o,
                    ALLOWANCE,
                    bounds.storage().unwrap(),
                )
                .unwrap();
            }
            super::super::super::read_checked(acquired, &o, ALLOWANCE).unwrap();
        });
    }
}

#[test]
fn c4_slice2_call_site_child_permutations_preserve_terminal_bijection() {
    permutations(0);
}
#[test]
fn c4_slice2_construction_child_permutations_preserve_terminal_bijection() {
    permutations(1);
}
#[test]
fn c4_slice2_iteration_child_permutations_preserve_terminal_bijection() {
    permutations(2);
}

#[test]
fn c4_slice2_iteration_equal_count_duplicate_omit_refuses_terminal() {
    let (mut m, _, _) = sites(2, true);
    m.callable_topology = Some(cm::build_topology_for_test(&m).unwrap());
    with_retained_source(m.clone(), false, |a| {
        super::super::super::read_checked(a, &AuthorityObservationV1::disabled(), ALLOWANCE)
            .unwrap();
    });
    assert!(
        m.callable_topology
            .as_mut()
            .unwrap()
            .c4_alias_second_iteration_for_test()
    );
    with_retained_source(m, false, |a| {
        let o = AuthorityObservationV1::disabled();
        let b = Bounds::query(a, &o).unwrap();
        for reverse in [false, true] {
            let native = scan(a, reverse, b, 2, &o, ALLOWANCE, 0).unwrap();
            assert!(matches!(
                terminal(a, &native, reverse, &o, ALLOWANCE, b.storage().unwrap()),
                Err(Error::ExtentMismatch)
            ));
        }
    });
}

fn ordinary_shared() -> (MonoCatModule, MonoCatId, MonoCatId) {
    let mut m = MonoCatModule::new(MonoCatGraph::new());
    let id = m
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    let helper = add_def(&mut m, id, "helper", DefinitionKind::Closure);
    let curry = m.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        SourceAnchor::Unknown,
    );
    let eval = m.graph.add_node(
        MonoCatNode::CatEval {
            closure: curry,
            arguments: smallvec::smallvec![id],
        },
        SourceAnchor::Unknown,
    );
    m.graph.application_argument_counts[eval] = Some(1);
    let pair = m.graph.add_node(
        MonoCatNode::CatFanout {
            left: eval,
            right: eval,
        },
        SourceAnchor::Unknown,
    );
    let root = m.graph.add_node(
        MonoCatNode::CatFanout {
            left: eval,
            right: pair,
        },
        SourceAnchor::Unknown,
    );
    add_def(&mut m, root, "owner_a", DefinitionKind::Function);
    add_def(&mut m, root, "owner_b", DefinitionKind::Function);
    annotate(&mut m, &[curry]);
    let scalar = m.callable_signatures.outputs_by_definition[helper].unwrap();
    let pair_object = m
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![scalar, scalar]));
    let output = m
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            scalar,
            pair_object
        ]));
    let protocol = m.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: output,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: m.callable_signatures.pure_effects,
    });
    for owner in [DefId::new(1), DefId::new(2)] {
        m.callable_signatures.by_definition[owner] = Some(protocol);
        m.callable_signatures.outputs_by_definition[owner] = Some(output);
    }
    (m, eval, id)
}

#[test]
fn c4_slice2_shared_ordinary_paths_bind_owner_node_and_ordinal() {
    let (m, node, _) = ordinary_shared();
    with_source(m, false, |a| {
        let o = AuthorityObservationV1::disabled();
        let b = Bounds::query(a, &o).unwrap();
        assert_eq!(b.scalars, [23, 44, 3, 0, 0, 0]);
        let expected: Vec<_> = [DefId::new(1), DefId::new(2)]
            .into_iter()
            .flat_map(|owner| {
                (0..3).map(move |path_ordinal| UseKey::Ordinary {
                    owner,
                    node,
                    path_ordinal,
                })
            })
            .collect();
        for reverse in [false, true] {
            let native = scan(a, reverse, b, 2, &o, ALLOWANCE, 0).unwrap();
            let mut keys: Vec<_> = native.uses.iter().map(OwnedUse::key).collect();
            keys.sort();
            assert_eq!(keys, expected);
            assert!(native.direct.is_empty());
            terminal(a, &native, reverse, &o, ALLOWANCE, b.storage().unwrap()).unwrap();
        }
        let mut c = super::super::super::read_checked(a, &o, ALLOWANCE).unwrap();
        c.uses.reverse();
        super::super::super::check(&c, a, &o, ALLOWANCE).unwrap();
    });
}

#[test]
fn c4_slice2_coherent_ordinary_equal_count_substitutions_reach_reverse_join() {
    for mutation in 0..4 {
        let (m, eval, id) = ordinary_shared();
        with_source(m, false, |a| {
            let o = AuthorityObservationV1::disabled();
            let mut c = super::super::super::read_checked(a, &o, ALLOWANCE).unwrap();
            let (baseline, baseline_spent) = operation_limit(usize::MAX);
            super::super::super::check(&c, a, &baseline, ALLOWANCE).unwrap();
            let position = c
                .uses
                .iter()
                .position(|u| {
                    u.key()
                        == UseKey::Ordinary {
                            owner: DefId::new(1),
                            node: eval,
                            path_ordinal: 1,
                        }
                })
                .unwrap();
            if mutation == 0 {
                let first = c
                    .uses
                    .iter()
                    .position(|u| {
                        u.key()
                            == UseKey::Ordinary {
                                owner: DefId::new(1),
                                node: eval,
                                path_ordinal: 0,
                            }
                    })
                    .unwrap();
                c.uses[position] = c.uses[first].clone();
            } else {
                let OwnedUse::Potential {
                    key,
                    owner,
                    node,
                    path_ordinal,
                    ..
                } = &mut c.uses[position]
                else {
                    panic!("ordinary Potential");
                };
                match mutation {
                    1 => *owner = DefId::new(0),
                    2 => *node = id,
                    3 => *path_ordinal = 3,
                    _ => unreachable!(),
                }
                *key = UseKey::Ordinary {
                    owner: *owner,
                    node: *node,
                    path_ordinal: *path_ordinal,
                };
            }
            let (observer, spent) = operation_limit(usize::MAX);
            assert_eq!(
                super::super::super::check(&c, a, &observer, ALLOWANCE),
                Err(Error::ExtentMismatch)
            );
            assert_eq!(
                *spent.borrow(),
                *baseline_spent.borrow(),
                "same full debit path reaches final independent comparison"
            );
        });
    }
}

#[test]
fn c4_slice2_nonempty_direct_emission_exact_and_one_short_are_bound() {
    with_source(direct_shared(), true, |a| {
        let b = Bounds::query(a, &AuthorityObservationV1::disabled()).unwrap();
        for reverse in [false, true] {
            // Header64; array/node initialization184; cleanup19; owner12;
            // forward visits helper Identity first, reverse starts caller_b.
            // Prefix includes Pending old/new overlap and the child reversal9.
            // Plus 1 per path frame before this row since S4-EVID-01 R3 (4f2966d:
            // the per-path charge 192 -> 193): forward target, caller_a root and
            // call (3); reverse caller_b root and call (2). Masked by U03 until
            // card 0067.
            let expected_prefix = if reverse { 794 + 2 } else { 1054 + 3 };
            for short in [false, true] {
                let (o, trace) = window_observer("c4 direct row", if short { 1 } else { 2 });
                let result = scan(a, reverse, b, 2, &o, ALLOWANCE, 0);
                let t = trace.borrow();
                assert_eq!(t.before, Some(expected_prefix));
                if short {
                    assert!(matches!(result, Err(Error::Observed(_))));
                    assert_eq!(t.spent, expected_prefix);
                    assert_eq!(t.denied, Some(2));
                    assert_eq!(t.after, None);
                } else {
                    assert_eq!(result.unwrap().direct.len(), 6);
                    assert_eq!(t.after, Some(expected_prefix + 2));
                }
                assert_eq!(t.after_refusal_attempts, 0);
            }
        }
    });
}

#[test]
fn c4_slice2_final_source_sort_exact_and_one_short_are_bound() {
    let (m, _, _) = sites(1, true);
    with_source(m, true, |a| {
        let b = Bounds::query(a, &AuthorityObservationV1::disabled()).unwrap();
        assert_eq!(
            (b.definitions, b.nodes, b.local, b.uses, b.seeds),
            (2, 4, 2, 0, 0)
        );
        // 2 keys * (ceil(log2(2))+1) * (16*2+16) = 192.
        // The independent full schedule before this last operation is 2510,
        // plus 1 per path frame since S4-EVID-01 R3 (4f2966d: the per-path
        // charge 192 -> 193 dispatches the static-Evidence source guard); four
        // frames here. The U03 hold masked this until card 0067.
        let schedule = 2510 + 4;
        let sort = 2 * 2 * (16 * 2 + 16);
        for reverse in [false, true] {
            let (exact, spent) = operation_limit(schedule + sort);
            let parts = scan(a, reverse, b, 2, &exact, ALLOWANCE, 0).unwrap();
            assert_eq!(parts.constructions.len(), 2);
            assert_eq!(spent.borrow().0, 2706);
            let (short, spent) = operation_limit(schedule + sort - 1);
            assert!(matches!(
                scan(a, reverse, b, 2, &short, ALLOWANCE, 0),
                Err(Error::Observed(_))
            ));
            assert_eq!(spent.borrow().0, schedule);
            assert_eq!(spent.borrow().1.last(), Some(&sort));
        }
    });
}

fn mixed_storage() -> usize {
    // Actual source: 3 definitions,13 allocated nodes,2 Curry sites,2 uses,
    // no Current/direct/transport seed; four offsets and five requested H slots.
    size_of::<Catalogue>()
        + 3 * size_of::<DefinitionInput>()
        + 6 * size_of::<u64>()
        + 13 * 4 * size_of::<usize>()
        + 2 * size_of::<Construction>()
        + 2 * size_of::<OwnedUse>()
        + 4 * size_of::<usize>()
        + 5 * size_of::<ProtocolArmInput>()
}

#[test]
fn c4_slice2_complete_comparison_work_and_coexistence_exact_one_short() {
    use super::super::super as catalogue;
    with_source(mixed_traversal(), false, |a| {
        let off = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(a, &off).unwrap();
        let forward = catalogue::read_unchecked(a, &off, ALLOWANCE).unwrap();
        let reverse = catalogue::scan_source(
            a,
            true,
            bounds,
            &off,
            ALLOWANCE,
            forward.retained_scratch_bytes,
        )
        .unwrap();
        let s = mixed_storage();
        assert_eq!(bounds.storage().unwrap(), s);
        let bytes = 2 * s + 4 * size_of::<KeyedIndex<UseKey>>();
        // Definitions + two sorted key indexes + complete source/CSR fields.
        let work =
            128 + 22 + 18 * 3 + 2 * (2 * 2 * (16 * 4 + 16)) + 64 * 2 + 2 * 4 + 16 * 2 + 4 + 2 + 32;
        assert_eq!(work, 1050);
        let (exact, spent) = operation_limit(48 + work);
        catalogue::authorize_comparison_storage(
            &forward,
            bounds,
            &exact,
            Allowance {
                scratch_bytes: bytes,
            },
        )
        .unwrap();
        catalogue::compare_catalogues(&forward, &reverse, 3, &exact).unwrap();
        assert_eq!(spent.borrow().0, 48 + work);
        let (short, trace) = window_observer("c4 complete comparison", work - 1);
        catalogue::authorize_comparison_storage(
            &forward,
            bounds,
            &short,
            Allowance {
                scratch_bytes: bytes,
            },
        )
        .unwrap();
        assert_eq!(trace.borrow().spent, 48);
        assert!(matches!(
            catalogue::compare_catalogues(&forward, &reverse, 3, &short),
            Err(Error::Observed(_))
        ));
        let t = trace.borrow();
        assert_eq!(
            (
                t.before,
                t.after,
                t.spent,
                t.denied,
                t.after_refusal_attempts
            ),
            (Some(48), None, 48, Some(work), 0)
        );
        drop(t);
        let (o, spent) = operation_limit(usize::MAX);
        assert_eq!(
            catalogue::authorize_comparison_storage(
                &forward,
                bounds,
                &o,
                Allowance {
                    scratch_bytes: bytes - 1
                }
            ),
            Err(Error::ScratchAllowance)
        );
        assert_eq!(*spent.borrow(), (48, vec![48]));
    });
}

#[test]
fn c4_slice2_compact_evaluator_work_and_bytes_exact_one_short() {
    with_source(mixed_traversal(), false, |a| {
        let c =
            super::super::super::read_checked(a, &AuthorityObservationV1::disabled(), ALLOWANCE)
                .unwrap();
        let (index, cache) = reservation_interval::compact_layout_for_test();
        assert_eq!(index, size_of::<u64>() + size_of::<usize>());
        assert_eq!(c.retained_scratch_bytes, mixed_storage());
        let bytes = mixed_storage() + 2 * size_of::<ProtocolUseInput<'_>>() + 3 * index + 3 * cache;
        let prefix = 8 + 24 * 2 + 22 + 32 + 8 * 2;
        let base = 4096
            + 3 * 3 * 32
            + 4 * 3
            + 512 * 3
            + 256 * 3
            + 128 * 2
            + 128 * 4
            + 16 * 3
            + (64 + 3) * 2
            + 64 * 4
            + 256
            // C4 Slice 3: one step per capped call or stage construction added
            // to the evaluator (scanner window 3, I1 1, four A raw workspaces
            // 4, B 1, the uniqueness index stage 7 = six capped calls plus its
            // stage construction, its frozen fold 7, ScanTotals 2).
            + 25;
        assert_eq!((prefix, base), (126, 8187));
        for mode in [
            EntryDerivationModeV1::Baseline,
            EntryDerivationModeV1::EntryV1,
        ] {
            let work = base
                + if mode == EntryDerivationModeV1::EntryV1 {
                    512
                } else {
                    0
                };
            let (exact, spent) = operation_limit(prefix + work);
            c.evaluate_selected(
                mode,
                &exact,
                Allowance {
                    scratch_bytes: bytes,
                },
            )
            .unwrap();
            assert_eq!(spent.borrow().0, prefix + work);
            let (short, trace) = window_observer("c4 compact evaluator", work - 1);
            assert!(matches!(
                c.evaluate_selected(
                    mode,
                    &short,
                    Allowance {
                        scratch_bytes: bytes
                    }
                ),
                Err(Error::Observed(_))
            ));
            let t = trace.borrow();
            assert_eq!(
                (
                    t.before,
                    t.after,
                    t.spent,
                    t.denied,
                    t.after_refusal_attempts
                ),
                (Some(prefix), None, prefix, Some(work), 0)
            );
            drop(t);
            let (short, spent) = operation_limit(usize::MAX);
            assert_eq!(
                c.evaluate_selected(
                    mode,
                    &short,
                    Allowance {
                        scratch_bytes: bytes - 1
                    }
                ),
                Err(Error::ScratchAllowance)
            );
            assert_eq!(*spent.borrow(), (prefix, vec![8, 48, 22, 48]));
        }
    });
}

#[test]
fn c4_slice2_zero_use_evaluator_has_index_without_cache() {
    with_source(direct_shared(), false, |a| {
        let c =
            super::super::super::read_checked(a, &AuthorityObservationV1::disabled(), ALLOWANCE)
                .unwrap();
        let s = size_of::<Catalogue>()
            + 3 * size_of::<DefinitionInput>()
            + 6 * size_of::<u64>()
            + 4 * 4 * size_of::<usize>()
            + 6 * (size_of::<DirectKey>() + size_of::<DirectInput>())
            + 4 * size_of::<usize>()
            + 3 * size_of::<ProtocolArmInput>();
        assert_eq!(c.retained_scratch_bytes, s);
        assert!(c.uses.is_empty());
        let (index, _) = reservation_interval::compact_layout_for_test();
        let bytes = s + 3 * index;
        c.evaluate(
            &AuthorityObservationV1::disabled(),
            Allowance {
                scratch_bytes: bytes,
            },
        )
        .unwrap();
        assert_eq!(
            c.evaluate(
                &AuthorityObservationV1::disabled(),
                Allowance {
                    scratch_bytes: bytes - 1
                }
            ),
            Err(Error::ScratchAllowance)
        );
    });
}

#[test]
fn c4_slice2_path_marker_layout_is_in_the_reserved_row() {
    let raw = size_of::<(DefId, MonoCatId)>() + size_of::<&[Box<[u16]>]>() + size_of::<bool>();
    let alignment = std::mem::align_of::<PathRow<'_>>();
    let expected = raw.div_ceil(alignment) * alignment;
    assert_eq!(size_of::<PathRow<'_>>(), expected);
    println!(
        "C4_R1_PATH_LAYOUT {}",
        serde_json::json!({"row_bytes": expected, "key_bytes": size_of::<(DefId, MonoCatId)>(), "borrowed_paths_bytes": size_of::<&[Box<[u16]>]>(), "marker_bytes": size_of::<bool>(), "alignment": alignment})
    );
}
