//! Native source-catalogue controls. These raw fixtures do not extend source admission.
use super::super::super::super as dimensions;
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
};
use crate::pcg::module::MonoCatDefinition;
use cm::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;

const ALLOWANCE: Allowance = Allowance {
    scratch_bytes: 8 * 1024 * 1024,
};

fn with_source<T>(
    mut module: MonoCatModule,
    no_v4: bool,
    run: impl FnOnce(&Acquired<'_>) -> T,
) -> T {
    module.callable_topology = Some(cm::build_topology_for_test(&module).unwrap());
    with_retained_source(module, no_v4, run)
}

fn with_retained_source<T>(
    module: MonoCatModule,
    no_v4: bool,
    run: impl FnOnce(&Acquired<'_>) -> T,
) -> T {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(n, id)| (id, n as u32 + 1))
            .collect(),
    );
    let disabled = AuthorityObservationV1::disabled();
    let mut without = module.clone();
    without.callable_topology = None;
    let mut acquired =
        dimensions::acquire(&module, None, &mode, &disabled, ALLOWANCE, &hmeta_profile).unwrap();
    if no_v4 {
        dimensions::complete::hmeta_wire::rebind_source(&mut acquired, &without, &disabled)
            .unwrap();
    }
    run(&acquired)
}

fn add_def(module: &mut MonoCatModule, root: MonoCatId, name: &str, kind: DefinitionKind) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Unknown,
    })
}

fn annotate(module: &mut MonoCatModule, callable_nodes: &[MonoCatId]) {
    let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    for def in module.definitions.keys() {
        module.callable_signatures.by_definition[def] = Some(protocol);
        module.callable_signatures.outputs_by_definition[def] = Some(scalar);
    }
    for node in callable_nodes {
        module.node_semantic_signatures[*node] = Some(SemanticMorphismSignature {
            source: scalar,
            target: callable,
        });
    }
}

fn direct_shared() -> MonoCatModule {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let id = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    let target = add_def(&mut module, id, "target", DefinitionKind::Function);
    let call = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: target,
            args: id,
        },
        SourceAnchor::Unknown,
    );
    module.graph.application_argument_counts[call] = Some(1);
    let pair = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: call,
            right: call,
        },
        SourceAnchor::Unknown,
    );
    let root = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: call,
            right: pair,
        },
        SourceAnchor::Unknown,
    );
    add_def(&mut module, root, "caller_a", DefinitionKind::Function);
    add_def(&mut module, root, "caller_b", DefinitionKind::Function);
    annotate(&mut module, &[]);
    module
}

fn current_shared(conflict: bool) -> MonoCatModule {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let current = module
        .graph
        .add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Unknown);
    let id = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    let call = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: current,
            arguments: smallvec::smallvec![id],
        },
        SourceAnchor::Unknown,
    );
    module.graph.application_argument_counts[call] = Some(1);
    let root = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: call,
            right: call,
        },
        SourceAnchor::Unknown,
    );
    let helper = add_def(&mut module, root, "helper", DefinitionKind::Closure);
    let fix = module
        .graph
        .add_node(MonoCatNode::CatFix { func: helper }, SourceAnchor::Unknown);
    add_def(&mut module, fix, "outer", DefinitionKind::Function);
    let other = add_def(
        &mut module,
        call,
        "other",
        if conflict {
            DefinitionKind::Closure
        } else {
            DefinitionKind::Function
        },
    );
    if conflict {
        let fix2 = module
            .graph
            .add_node(MonoCatNode::CatFix { func: other }, SourceAnchor::Unknown);
        add_def(&mut module, fix2, "outer2", DefinitionKind::Function);
        annotate(&mut module, &[current, fix, fix2]);
    } else {
        annotate(&mut module, &[current, fix]);
    }
    module
}

#[test]
fn c4_slice2_native_source_has_no_topology_input() {
    let (module, _) = occurrence_origin_fixture(0);
    with_source(module, true, |acquired| {
        assert!(acquired.module.callable_topology.is_none());
        let observer = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(acquired, &observer).unwrap();
        let forward = scan(acquired, false, bounds, 2, &observer, ALLOWANCE, 0).unwrap();
        let reverse = scan(acquired, true, bounds, 2, &observer, ALLOWANCE, 0).unwrap();
        assert_eq!(forward.definitions, reverse.definitions);
        assert_eq!(forward.constructions, reverse.constructions);
        assert_eq!(forward.offsets, [0, 0, 1]);
        assert_eq!(forward.arms, [ProtocolArmInput { definition_key: 0 }]);
        assert_eq!(forward.offsets, reverse.offsets);
        assert_eq!(forward.arms, reverse.arms);
        assert_eq!(forward.noncurrent, 2);
        assert_eq!(forward.candidate_edges, 3);
        let mut keys: Vec<_> = forward.uses.iter().map(OwnedUse::key).collect();
        keys.sort();
        assert_eq!(
            keys,
            (0..3)
                .map(|invocation_ordinal| UseKey::Traversal { invocation_ordinal })
                .collect::<Vec<_>>()
        );
    });
}

#[test]
fn c4_slice2_path_ordinals_reset_per_owner_and_preserve_repeated_paths() {
    with_source(direct_shared(), false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        assert_eq!(
            acquired.b12.as_ref().unwrap().scalars.source_operands(),
            [17, 28, 3, 6, 0, 0]
        );
        assert!(acquired.b12.as_ref().unwrap().local.is_empty());
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        assert_eq!(catalogue.direct.len(), 6);
        for owner in [DefId::new(1), DefId::new(2)] {
            let ordinals: Vec<_> = catalogue
                .direct_keys
                .iter()
                .filter(|k| k.owner == owner)
                .map(|k| k.path_ordinal)
                .collect();
            assert_eq!(ordinals, [0, 1, 2]);
        }
        assert_eq!(catalogue.d.open_dependencies, 0);
        assert_eq!(catalogue.d.index.candidate_edges, 0);
    });
}

#[test]
fn c4_slice2_current_unique_site_and_raw_nonhelper_occurrences_are_distinct() {
    with_source(current_shared(false), false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(acquired, &disabled).unwrap();
        assert_eq!(bounds.scalars[3], 3);
        assert_eq!(bounds.scalars[5], 3);
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        assert_eq!(catalogue.direct.len(), 2);
        assert_eq!(
            catalogue
                .source_constructions
                .iter()
                .filter(|s| s.kind == CallableConstructionKind::CurrentClosure)
                .count(),
            1
        );
        assert_eq!(catalogue.source.topology_constructions, 2);
        assert_eq!(catalogue.definitions[0].current_closures, 2);
        assert_eq!(catalogue.definitions[0].origin_catalogue, 1);
        assert_eq!(catalogue.definitions[0].max_origin_list, 1);
    });
}

#[test]
fn c4_slice2_conflicting_recursive_helpers_preserve_bootstrap_refusal() {
    let module = current_shared(true);
    assert!(matches!(
        cm::build_topology_for_test(&module),
        Err(cm::CallableMaterializationError::InvalidCurrentClosure { .. })
    ));
}

#[test]
fn c4_slice2_coherent_helper_and_csr_mutations_reach_independent_check() {
    for mutation in 0..4 {
        let (module, _) = occurrence_origin_fixture(0);
        with_source(module, false, |acquired| {
            let disabled = AuthorityObservationV1::disabled();
            let mut catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
            match mutation {
                0 => catalogue.potential_arms[0].definition_key = 1,
                1 => catalogue.potential_offsets[1] = 1,
                2 => catalogue.source_constructions[0].helper = DefId::new(1),
                3 => {
                    if let OwnedUse::Potential { owner, .. } = &mut catalogue.uses[0] {
                        *owner = DefId::new(0);
                    }
                }
                _ => unreachable!(),
            }
            assert_eq!(
                super::super::check(&catalogue, acquired, &disabled, ALLOWANCE),
                Err(Error::ExtentMismatch)
            );
        });
    }
}

#[test]
fn c4_slice2_source_storage_refuses_before_arrays() {
    let (module, _) = occurrence_origin_fixture(0);
    with_source(module, false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(acquired, &disabled).unwrap();
        // Independent census of requested containers, including transient arrays.
        let requested = size_of::<Catalogue>()
            + 2 * size_of::<DefinitionInput>()
            + 4 * size_of::<u64>()
            + acquired.module.graph.nodes.len() * 4 * size_of::<usize>()
            + 2 * size_of::<Construction>()
            + 3 * size_of::<OwnedUse>()
            + 3 * size_of::<usize>()
            + 4 * size_of::<ProtocolArmInput>();
        assert_eq!(bounds.storage().unwrap(), requested);
        println!(
            "C4_SLICE2_LAYOUT catalogue={} definition={} construction={} direct_key={} direct={} use={} view={} arm={} path_row={} pending={} requested={}",
            size_of::<Catalogue>(),
            size_of::<DefinitionInput>(),
            size_of::<Construction>(),
            size_of::<DirectKey>(),
            size_of::<DirectInput>(),
            size_of::<OwnedUse>(),
            size_of::<ProtocolUseInput<'_>>(),
            size_of::<ProtocolArmInput>(),
            size_of::<PathRow<'_>>(),
            size_of::<transport::PendingFrame>(),
            requested
        );

        assert!(matches!(
            scan(
                acquired,
                false,
                bounds,
                2,
                &disabled,
                Allowance {
                    scratch_bytes: requested - 1
                },
                0
            ),
            Err(Error::ScratchAllowance)
        ));
        // Exact scan array allowance can reach the later independent Pending
        // allowance; adding one frame permits this fixture's first operation.
        assert_eq!(
            scratch(
                requested,
                Allowance {
                    scratch_bytes: requested
                }
            ),
            Ok(())
        );
        assert_eq!(
            scratch(
                requested,
                Allowance {
                    scratch_bytes: requested - 1
                }
            ),
            Err(Error::ScratchAllowance)
        );
    });
}

fn mixed_traversal() -> MonoCatModule {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let anchor = SourceAnchor::Synthetic;
    let id = module
        .graph
        .add_node(MonoCatNode::CatIdentity, anchor.clone());
    let helper = add_def(&mut module, id, "first", DefinitionKind::Closure);
    let second_root = module
        .graph
        .add_node(MonoCatNode::CatIdentity, anchor.clone());
    let other = add_def(&mut module, second_root, "second", DefinitionKind::Closure);
    let curry = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        anchor.clone(),
    );
    let curry2 = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: other,
            captures: smallvec::smallvec![],
        },
        anchor.clone(),
    );
    let fst = module.graph.add_node(MonoCatNode::CatFst, anchor.clone());
    let snd = module.graph.add_node(MonoCatNode::CatSnd, anchor.clone());
    let closed_input = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: curry,
            right: snd,
        },
        anchor.clone(),
    );
    let open_input = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: fst,
            right: snd,
        },
        anchor.clone(),
    );
    let traversal = module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
            arity: 2,
        },
        anchor.clone(),
    );
    let closed = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: traversal,
            inner: closed_input,
        },
        anchor.clone(),
    );
    let open = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: traversal,
            inner: open_input,
        },
        anchor.clone(),
    );
    let both = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: closed,
            right: open,
        },
        anchor.clone(),
    );
    let root = module.graph.add_node(
        MonoCatNode::CatFanout {
            left: both,
            right: curry2,
        },
        anchor,
    );
    let owner = add_def(&mut module, root, "owner", DefinitionKind::Function);
    annotate(&mut module, &[curry, curry2]);
    let protocol = module.callable_signatures.by_definition[helper].unwrap();
    let scalar = module.callable_signatures.outputs_by_definition[helper].unwrap();
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    let domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            callable, scalar
        ]));
    let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[owner] = Some(owner_protocol);
    module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
        source: domain,
        target: scalar,
    });
    module
}

#[test]
fn c4_slice2_natural_open_closed_share_two_helper_potential() {
    with_source(mixed_traversal(), false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let topology = acquired.module.callable_topology.as_ref().unwrap();
        let [closed, open] = topology.traversal_invocations() else {
            panic!("two actual uses");
        };
        assert!(
            matches!(&closed.candidates, CallableCandidateKnowledge::Closed { candidates } if candidates.len() == 1 && candidates[0].definition == DefId::new(0))
        );
        assert_eq!(open.candidates, CallableCandidateKnowledge::Open);
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        assert_eq!(
            catalogue.source_bounds.unwrap().scalars,
            [15, 34, 4, 0, 0, 0]
        );
        assert_eq!(catalogue.potential_offsets, [0, 0, 0, 2]);
        assert_eq!(
            catalogue.potential_arms,
            [
                ProtocolArmInput { definition_key: 0 },
                ProtocolArmInput { definition_key: 1 }
            ]
        );
        assert_eq!(catalogue.terminal.v4_candidate_slots, 1);
        assert_eq!(catalogue.terminal.native_candidate_edges, 4);
        assert_eq!(
            (
                catalogue.definitions[2].origin_catalogue,
                catalogue.definitions[2].max_origin_list
            ),
            (2, 1)
        );
        for mode in [
            EntryDerivationModeV1::Baseline,
            EntryDerivationModeV1::EntryV1,
        ] {
            let result = catalogue
                .evaluate_selected(mode, &disabled, ALLOWANCE)
                .unwrap();
            println!(
                "C4_SLICE2_ORACLE {}",
                catalogue.oracle_json_selected(mode, &result).unwrap()
            );
        }
    });
}

#[test]
fn c4_slice2_natural_multiarm_containment_and_all_six_terms() {
    let (module, _, _) = cm::usage_linearity_handoff_v5::tests::opposite_candidate_order_fixture();
    with_source(module, false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        assert_eq!(
            catalogue.source_bounds.unwrap().scalars,
            [10, 15, 3, 0, 0, 0]
        );
        assert_eq!(catalogue.terminal.v4_candidate_slots, 2);
        assert_eq!(catalogue.terminal.native_candidate_edges, 2);
        let closed = acquired
            .module
            .callable_topology
            .as_ref()
            .unwrap()
            .traversal_invocations();
        assert!(
            matches!(&closed[0].candidates, CallableCandidateKnowledge::Closed { candidates } if candidates.len() == 2)
        );
        // Comparison with the still-retained V4-fed pricing implementation is
        // supplemental conservatism evidence, not independent A/C/D execution.
        let legacy = super::super::scan(
            acquired,
            false,
            super::super::measure_population(acquired).unwrap(),
        )
        .unwrap();
        for mode in [
            EntryDerivationModeV1::Baseline,
            EntryDerivationModeV1::EntryV1,
        ] {
            let result = catalogue
                .evaluate_selected(mode, &disabled, ALLOWANCE)
                .unwrap();
            let earlier = legacy
                .evaluate_selected(mode, &disabled, ALLOWANCE)
                .unwrap();
            let current_views = catalogue.use_inputs().unwrap();
            let old_views = legacy.use_inputs().unwrap();
            let profile = match mode {
                EntryDerivationModeV1::Baseline => {
                    reservation_interval::DerivationProfile::Baseline
                }
                EntryDerivationModeV1::EntryV1 => reservation_interval::DerivationProfile::EntryV1,
            };
            let a = reservation_interval::diagnostic_for_evaluation(
                &catalogue.input(&current_views),
                profile,
                &result,
            )
            .unwrap();
            let b = reservation_interval::diagnostic_for_evaluation(
                &legacy.input(&old_views),
                profile,
                &earlier,
            )
            .unwrap();
            let terms = [
                "top.U_F",
                "top.f_plus_U_Fv",
                if mode == EntryDerivationModeV1::EntryV1 {
                    "top.f_plus_10_plus_U_W"
                } else {
                    "top.f_plus_6_plus_U_W"
                },
                "top.f_plus_r_W",
                "top.r_W_plus_U_I",
                "top.r_W",
            ];
            for term in terms {
                let av = a
                    .named_values()
                    .iter()
                    .find(|v| v.name.as_str() == term)
                    .expect("named native term");
                let bv = b
                    .named_values()
                    .iter()
                    .find(|v| v.name.as_str() == term)
                    .expect("named predecessor term");
                assert!(av.value >= bv.value, "{term}");
            }
            assert!(result.interval >= earlier.interval);
            println!(
                "C4_SLICE2_ORACLE {}",
                catalogue.oracle_json_selected(mode, &result).unwrap()
            );
        }
    });
}

fn operation_limit(
    limit: usize,
) -> (
    AuthorityObservationV1,
    std::rc::Rc<std::cell::RefCell<(usize, Vec<usize>)>>,
) {
    use cm::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    let state = std::rc::Rc::new(std::cell::RefCell::new((0usize, Vec::new())));
    let captured = std::rc::Rc::clone(&state);
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        if kind != AuthorityWorkV1::Operation {
            return Ok(());
        }
        let mut s = captured.borrow_mut();
        s.1.push(amount);
        if s.0.checked_add(amount).unwrap() > limit {
            return Err(AuthorityObservationFailureV1::Limit {
                resource: "C4 Slice 2 operation",
                limit,
            });
        }
        s.0 += amount;
        Ok(())
    });
    (observer, state)
}

#[test]
fn c4_slice2_bound_query_exact_and_one_short_enumerate_fields() {
    with_source(mixed_traversal(), false, |acquired| {
        // Header fields/length predicates:32; 3 columns x 3 rows, with one
        // read and one checked fold operation per cell:18.
        let expected = 32 + 3 * 3 * 2;
        let (exact, spent) = operation_limit(expected);
        let bounds = Bounds::query(acquired, &exact).unwrap();
        assert_eq!(bounds.uses, 2);
        assert_eq!(*spent.borrow(), (50, vec![32, 18]));
        let (short, spent) = operation_limit(expected - 1);
        assert!(matches!(
            Bounds::query(acquired, &short),
            Err(Error::Observed(_))
        ));
        assert_eq!(*spent.borrow(), (32, vec![32, 18]));
        assert_eq!(acquired.b12.as_ref().unwrap().retained.total, 2);
    });
}

#[test]
fn c4_slice2_path_lookup_exact_and_one_short_precede_access() {
    let p: Box<[u16]> = Box::new([0]);
    let paths = [p];
    let row = [((DefId::new(0), MonoCatId::new(0)), paths.as_slice(), false)];
    // Header/range/error16 + returned index1 + one key comparison group8.
    let (exact, spent) = operation_limit(17 + 8);
    assert_eq!(
        path_lookup(&row, DefId::new(0), MonoCatId::new(0), &exact).unwrap(),
        paths
    );
    assert_eq!(spent.borrow().0, 25);
    let (short, spent) = operation_limit(24);
    assert!(matches!(
        path_lookup(&row, DefId::new(99), MonoCatId::new(99), &short),
        Err(Error::Observed(_))
    ));
    assert_eq!(spent.borrow().0, 0);
    assert_eq!(
        path_lookup(
            &row,
            DefId::new(99),
            MonoCatId::new(99),
            &AuthorityObservationV1::disabled()
        ),
        Err(Error::ExtentMismatch)
    );
}

#[test]
fn c4_slice2_all_raw_scalar_mutations_reach_independent_source_walk() {
    for selector in 0..6 {
        with_source(direct_shared(), true, |acquired| {
            let disabled = AuthorityObservationV1::disabled();
            let baseline = Bounds::query(acquired, &disabled).unwrap();
            scan(acquired, false, baseline, 2, &disabled, ALLOWANCE, 0).unwrap();
            let mut changed = baseline;
            changed.scalars[selector] += 1;
            assert!(matches!(
                scan(acquired, false, changed, 2, &disabled, ALLOWANCE, 0),
                Err(Error::ExtentMismatch)
            ));
            assert!(matches!(
                scan(acquired, true, changed, 2, &disabled, ALLOWANCE, 0),
                Err(Error::ExtentMismatch)
            ));
        });
    }
}

#[test]
fn c4_slice2_site_claim_exact_and_one_short_preserve_marker() {
    let paths: [Box<[u16]>; 1] = [Box::new([0])];
    let mut rows = [((DefId::new(0), MonoCatId::new(1)), paths.as_slice(), false)];
    // Eight scalar effects are listed at claim_site; no successful replay total.
    let (short, spent) = operation_limit(7);
    assert!(matches!(
        claim_site(&mut rows, 0, &short),
        Err(Error::Observed(_))
    ));
    assert!(!rows[0].2);
    assert_eq!(*spent.borrow(), (0, vec![8]));
    let (exact, spent) = operation_limit(8);
    claim_site(&mut rows, 0, &exact).unwrap();
    assert!(rows[0].2);
    assert_eq!(*spent.borrow(), (8, vec![8]));
    assert_eq!(
        claim_site(&mut rows, 0, &AuthorityObservationV1::disabled()),
        Err(Error::ExtentMismatch)
    );
}

#[test]
fn c4_slice2_borrowed_view_exact_and_one_short_keep_prior_charge() {
    with_source(mixed_traversal(), false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        // Two views: variant, owner, offset pair, checked range, conversion,
        // descriptor write, loop and cleanup =24 each; layout query =8.
        let (exact, spent) = operation_limit(8 + 24 * 2);
        let (views, bytes) = catalogue.checked_use_inputs(&exact, ALLOWANCE).unwrap();
        assert_eq!(views.len(), 2);
        assert_eq!(bytes, 2 * size_of::<ProtocolUseInput<'_>>());
        assert_eq!(*spent.borrow(), (56, vec![8, 48]));
        drop(views);
        let (short, spent) = operation_limit(55);
        assert!(matches!(
            catalogue.checked_use_inputs(&short, ALLOWANCE),
            Err(Error::Observed(_))
        ));
        assert_eq!(*spent.borrow(), (8, vec![8, 48]));
        let requested = catalogue.retained_scratch_bytes + 2 * size_of::<ProtocolUseInput<'_>>();
        let (views, _) = catalogue
            .checked_use_inputs(
                &disabled,
                Allowance {
                    scratch_bytes: requested,
                },
            )
            .unwrap();
        assert_eq!(views.len(), 2);
        drop(views);
        let (short, spent) = operation_limit(usize::MAX);
        assert!(matches!(
            catalogue.checked_use_inputs(
                &short,
                Allowance {
                    scratch_bytes: requested - 1
                }
            ),
            Err(Error::ScratchAllowance)
        ));
        assert_eq!(*spent.borrow(), (8, vec![8]));
        super::super::check(&catalogue, acquired, &disabled, ALLOWANCE).unwrap();
    });
}

#[test]
fn c4_slice2_static_reference_keeps_declaration_to_helper_join() {
    let (module, declaration, helper, owner) =
        cm::usage_linearity_handoff_v5::cc1_entrance_baselines::raw_reference_fixture(0);
    let owner = owner.unwrap();
    assert_ne!(declaration, helper);
    with_source(module, false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        let sites: Vec<_> = catalogue
            .source_constructions
            .iter()
            .filter(|s| s.kind == CallableConstructionKind::StaticDefinitionReference)
            .collect();
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].owner, owner);
        assert_eq!(sites[0].helper, helper);
        assert_eq!(sites[0].paths, 1);
        assert_eq!(
            acquired.module.static_definition_targets[sites[0].node],
            Some(declaration)
        );
        assert_eq!(
            catalogue.source_bounds.unwrap().scalars,
            [11, 12, 2, 0, 0, 1]
        );
        assert_eq!(catalogue.source_constructions.len(), 3);
        assert_eq!(catalogue.terminal.native_candidate_edges, 2);
    });
}

#[test]
fn c4_slice2_raw_transport_twins_retain_receiving_owner_helper() {
    let worker = std::thread::Builder::new().name("c4-transport-control".into())
        .stack_size(64 * 1024 * 1024).spawn(|| {
            for mixed in [false, true] {
                let (module, owner, helper) =
                    cm::usage_linearity_handoff_v5::i2b_candidate_origin::fms1_tests::c4_raw_fixture(mixed);
                with_source(module, false, |acquired| {
                    let disabled = AuthorityObservationV1::disabled();
                    let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
                    let census = acquired.b12.as_ref().unwrap();
                    let seeds: Vec<_> = census.retained.seeds.iter().filter(|s| s.dest_owner == owner && s.helper == helper).collect();
                    assert!(!seeds.is_empty(), "actual retained receiving-owner seed");
                    let start = catalogue.potential_offsets[owner.index()];
                    let end = catalogue.potential_offsets[owner.index()+1];
                    assert!(catalogue.potential_arms[start..end].contains(&ProtocolArmInput { definition_key: helper.index() as u64 }));
                    assert!(catalogue.uses.iter().any(|u| matches!(u, OwnedUse::Potential { owner: o, .. } if *o == owner)));
                    let result = catalogue.evaluate(&disabled, ALLOWANCE).unwrap();
                    println!("C4_SLICE2_RAW_TRANSPORT mixed={mixed} owner={} helper={} seed_count={} H={:?} interval={}",
                        owner.index(), helper.index(), seeds.len(), &catalogue.potential_arms[start..end], result.interval);
                });
            }
        }).unwrap();
    if let Err(payload) = worker.join() {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn c4_slice2_source_current_conflict_is_separate_from_bootstrap_refusal() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let valid = current_shared(false);
    let placeholder = cm::build_topology_for_test(&valid).unwrap();
    let mut raw = current_shared(true);
    // Census acquisition borrows an explicitly nonauthoritative placeholder
    // solely for its retained extent fields. Source scan receives no topology.
    raw.callable_topology = Some(placeholder);
    let mode = PrivateI2paSourceModeV1::Fixture(
        raw.definitions
            .keys()
            .enumerate()
            .map(|(i, d)| (d, i as u32 + 1))
            .collect(),
    );
    let disabled = AuthorityObservationV1::disabled();
    let mut without = raw.clone();
    without.callable_topology = None;
    let mut acquired =
        dimensions::acquire(&raw, None, &mode, &disabled, ALLOWANCE, &hmeta_profile).unwrap();
    dimensions::complete::hmeta_wire::rebind_source(&mut acquired, &without, &disabled).unwrap();
    let bounds = Bounds::query(&acquired, &disabled).unwrap();
    assert_eq!(bounds.local, 2); // two Fix constructors, for two different helpers
    assert_eq!(bounds.scalars[5], 3); // shared Current: twice in helper0, once in helper2
    for reverse in [false, true] {
        let (observer, trace) = operation_limit(usize::MAX);
        assert!(matches!(
            scan(&acquired, reverse, bounds, 2, &observer, ALLOWANCE, 0),
            Err(Error::ExtentMismatch)
        ));
        // Last accepted operation is the full source Current association pass:
        // two Fix sites + two unique (owner,current-node) sites; no later
        // direct fold, population fold or helper-union operation was executed.
        assert_eq!(trace.borrow().1.last(), Some(&(64 * 4)));
    }
}

#[test]
fn c4_slice2_scalar_only_scan_exact_work_and_one_short_are_operation_bound() {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let id = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    add_def(&mut module, id, "identity", DefinitionKind::Function);
    annotate(&mut module, &[]);
    with_source(module, true, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(acquired, &disabled).unwrap();
        assert_eq!(bounds.scalars, [1, 0, 0, 0, 0, 0]);
        assert_eq!(bounds.local, 0);
        // Independent schedule: headers64; 4 node + 2 owner arrays and owner
        // rows56; reserved offset/arm cleanup3; owner12; Pending16+1; frame193;
        // construction-kind query40; scalar equality8; marginals24; weights128;
        // one owner union48. No observed-event total is used as the allowance.
        let expected = 64 + 56 + 3 + 12 + 16 + 1 + 193 + 40 + 8 + 24 + 128 + 48;
        assert_eq!(expected, 593);
        for reverse in [false, true] {
            let (exact, spent) = operation_limit(expected);
            let got = scan(acquired, reverse, bounds, 1, &exact, ALLOWANCE, 0).unwrap();
            assert_eq!(got.definitions[0].structural_occurrences, 1);
            assert!(got.direct.is_empty() && got.uses.is_empty() && got.arms.is_empty());
            assert_eq!(spent.borrow().0, expected);
            let (short, spent) = operation_limit(expected - 1);
            assert!(matches!(
                scan(acquired, reverse, bounds, 1, &short, ALLOWANCE, 0),
                Err(Error::Observed(_))
            ));
            assert_eq!(spent.borrow().0, expected - 48);
            assert_eq!(spent.borrow().1.last(), Some(&48));
            let prefix = 64 + 56 + 3 + 12 + 16 + 1;
            let (short, spent) = operation_limit(prefix + 193 - 1);
            assert!(matches!(
                scan(acquired, reverse, bounds, 1, &short, ALLOWANCE, 0),
                Err(Error::Observed(_))
            ));
            assert_eq!(spent.borrow().0, prefix);
            assert_eq!(spent.borrow().1.last(), Some(&193));
        }
    });
}

#[test]
fn c4_slice2_pending_replacement_exact_bytes_and_one_short_are_distinct() {
    with_source(direct_shared(), true, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        let bounds = Bounds::query(acquired, &disabled).unwrap();
        let arrays = size_of::<Catalogue>()
            + 3 * size_of::<DefinitionInput>()
            + 6 * size_of::<u64>()
            + 4 * 4 * size_of::<usize>()
            + 6 * (size_of::<DirectKey>() + size_of::<DirectInput>())
            + 4 * size_of::<usize>()
            + 3 * size_of::<ProtocolArmInput>();
        assert_eq!(bounds.storage().unwrap(), arrays);
        // This DFS has at most two pending frames. Replacing capacity1 by2
        // keeps both allocations live: 3 frames, not 2.
        let peak = arrays + (1 + 2) * size_of::<transport::PendingFrame>();
        for reverse in [false, true] {
            let exact = scan(
                acquired,
                reverse,
                bounds,
                2,
                &disabled,
                Allowance {
                    scratch_bytes: peak,
                },
                0,
            )
            .unwrap();
            assert_eq!(exact.direct.len(), 6);
            let (observer, trace) = operation_limit(usize::MAX);
            assert!(matches!(
                scan(
                    acquired,
                    reverse,
                    bounds,
                    2,
                    &observer,
                    Allowance {
                        scratch_bytes: peak - 1
                    },
                    0
                ),
                Err(Error::ScratchAllowance)
            ));
            assert_eq!(trace.borrow().1.last(), Some(&16)); // Pending header accepted; copy not attempted
        }
    });
}

#[test]
fn c4_slice2_equal_length_v4_call_and_construction_aliases_fail_terminal_join() {
    for construction in [false, true] {
        let mut module = if construction {
            occurrence_origin_fixture(0).0
        } else {
            direct_shared()
        };
        module.callable_topology = Some(cm::build_topology_for_test(&module).unwrap());
        with_retained_source(module.clone(), false, |acquired| {
            let disabled = AuthorityObservationV1::disabled();
            super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        });
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .c4_alias_second_row_for_test(construction)
        );
        with_retained_source(module, false, |acquired| {
            let disabled = AuthorityObservationV1::disabled();
            let bounds = Bounds::query(acquired, &disabled).unwrap();
            for reverse in [false, true] {
                let native = scan(acquired, reverse, bounds, 2, &disabled, ALLOWANCE, 0).unwrap();
                assert!(matches!(
                    terminal(
                        acquired,
                        &native,
                        reverse,
                        &disabled,
                        ALLOWANCE,
                        bounds.storage().unwrap()
                    ),
                    Err(Error::ExtentMismatch)
                ));
            }
        });
    }
}

#[test]
fn c4_slice2_nonhelper_current_call_does_not_demand_omitted_argument_authority() {
    let mut module = current_shared(false);
    let call = module.definitions[DefId::new(2)].root;
    let MonoCatNode::CatEval { closure, .. } = module.graph.nodes[call] else {
        panic!("fixture");
    };
    module.definitions[DefId::new(0)].root = closure;
    module.graph.application_argument_counts[call] = None;
    with_source(module, false, |acquired| {
        let disabled = AuthorityObservationV1::disabled();
        assert!(
            acquired
                .module
                .callable_topology
                .as_ref()
                .unwrap()
                .call_sites()
                .is_empty()
        );
        let catalogue = super::super::read_checked(acquired, &disabled, ALLOWANCE).unwrap();
        assert_eq!(catalogue.source_bounds.unwrap().scalars[3], 1); // raw occurrence
        assert!(catalogue.direct.is_empty()); // existing source rule omits it
    });
}

// Raw fixture entrance, not production-textual admission. Actual A/B/C and D
// are issued by the checked reservation's producer and independently validated.
fn checked_alpha_continuation(module: MonoCatModule, expected_arms: usize, expected_open: usize) {
    use super::super::super as complete;
    use cm::usage_linearity_handoff_v5::i2b_candidate_origin::OriginAwareCandidateKnowledgeV1;
    with_source(module, false, |acquired| {
        let observer = AuthorityObservationV1::disabled();
        let catalogue = super::super::read_checked(acquired, &observer, ALLOWANCE).unwrap();
        for profile in [
            complete::SelectedProfile::default(),
            complete::SelectedProfile::entry(),
        ] {
            let mode = profile.mode();
            let price = catalogue
                .evaluate_selected(mode, &observer, ALLOWANCE)
                .unwrap();
            let policy = complete::Policy::selected(profile);
            let options = complete::Options::default();
            let mut reservation = complete::acquire_checked(
                acquired.module,
                None,
                acquired.mode,
                &observer,
                &policy,
                &mut complete::authorize_b12_stage,
                &options,
            )
            .expect("same raw source has checked reservation custody");
            assert_eq!(reservation.value() as u64, price.interval);
            let reservation_value = reservation.value();
            let authenticated = reservation
                .produce_authenticated_inputs(&observer, None)
                .expect("actual A/B/C production and independent authentication complete");
            assert!(options.trace.borrow().frozen_inputs_derived);
            assert!(options.trace.borrow().frozen_inputs_validated);
            assert!(authenticated.inputs.ordinary.invocations.is_empty());
            let v4 = acquired
                .module
                .callable_topology
                .as_ref()
                .unwrap()
                .traversal_invocations();
            assert_eq!(authenticated.inputs.traversal.invocations.len(), v4.len());
            let mut arms_seen = 0;
            let mut open_seen = 0;
            let mut coordinates = std::collections::BTreeSet::new();
            for invocation in &authenticated.inputs.traversal.invocations {
                assert!(coordinates.insert((
                    invocation.owner_definition,
                    invocation.structural_occurrence.to_vec()
                )));
                let retained = v4
                    .iter()
                    .find(|r| {
                        r.owner_definition == invocation.owner_definition
                            && r.structural_occurrence == invocation.structural_occurrence
                    })
                    .expect("actual A coordinate corresponds to this source use");
                assert_eq!(invocation.callback_component_path.as_ref(), &[0]);
                assert_eq!(invocation.primitive, retained.primitive);
                let owner = catalogue
                    .definitions
                    .iter()
                    .position(|row| row.key == invocation.owner_definition.index() as u64)
                    .unwrap();
                let potential = &catalogue.potential_arms
                    [catalogue.potential_offsets[owner]..catalogue.potential_offsets[owner + 1]];
                assert_eq!(
                    potential.len(),
                    2,
                    "both source helpers remain in this owner's H"
                );
                match &invocation.candidates {
                    OriginAwareCandidateKnowledgeV1::Open => {
                        open_seen += 1;
                        assert_eq!(retained.candidates, CallableCandidateKnowledge::Open);
                    }
                    OriginAwareCandidateKnowledgeV1::Closed { arms } => {
                        arms_seen += arms.len();
                        for arm in arms.iter() {
                            assert!(
                                potential
                                    .iter()
                                    .any(|h| h.definition_key == arm.definition.index() as u64)
                            );
                            assert!(
                                arm.origins.len() as u64
                                    <= catalogue.definitions[owner].max_origin_list
                            );
                        }
                    }
                }
            }
            assert_eq!(arms_seen, expected_arms);
            assert_eq!(open_seen, expected_open);
            let checked = authenticated
                .derive(&observer)
                .expect("actual D derivation completes under the installed profile");
            let actual = complete::authoritative_predecessor_stage_census(
                acquired.extents.source_records,
                checked.core(),
            )
            .unwrap();
            let independent = complete::independently_reconstruct_predecessor_stage_census(
                acquired.extents.source_records,
                checked.core(),
            )
            .unwrap();
            assert_eq!(actual, independent);
            assert!(actual <= reservation_value);
            let stage_ledger = super::super::super::super::super::c4_actual_peak_ledger_for_test(
                acquired.module,
                &authenticated.inputs,
                checked.core(),
            );
            let priced: serde_json::Value =
                serde_json::from_str(&catalogue.oracle_json_selected(mode, &price).unwrap())
                    .unwrap();
            let operand = |name: &str| -> u64 {
                let matches: Vec<_> = priced["output"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|v| v["name"] == name)
                    .collect();
                assert_eq!(matches.len(), 1, "unique named price operand {name}");
                matches[0]["value"].as_u64().unwrap()
            };
            for (family, observed, name) in [
                ("C", "builder_peak_bound", "c.peak"),
                ("C", "validator_peak_bound", "c.validator.peak"),
                ("D", "native_peak_bound", "d.native.peak"),
                ("D", "validator_peak_bound", "d.validator.peak"),
                ("D", "wrapper_peak_bound", "wrapper.peak"),
            ] {
                let reconstructed = stage_ledger[family][observed].as_u64().unwrap();
                assert!(
                    reconstructed <= operand(name),
                    "{name}: source-derived live bound {reconstructed} exceeds price {}",
                    operand(name)
                );
            }
            let names = [
                "top.U_F",
                "top.f_plus_U_Fv",
                if mode == EntryDerivationModeV1::EntryV1 {
                    "top.f_plus_10_plus_U_W"
                } else {
                    "top.f_plus_6_plus_U_W"
                },
                "top.f_plus_r_W",
                "top.r_W_plus_U_I",
                "top.r_W",
            ];
            for (term, name) in stage_ledger["six_terms_bound"]
                .as_array()
                .unwrap()
                .iter()
                .zip(names)
            {
                assert!(
                    term.as_u64().unwrap() <= operand(name),
                    "{name}: {term} exceeds {}",
                    operand(name)
                );
            }
            // Complete independent Python evaluation consumes this input/output
            // after the run; the source-derived ledger consumes neither one.
            println!("\n{}", priced);
            drop(authenticated);
            checked
                .consume(None, &observer)
                .expect("retained terminal integrity after full D/V4 comparison and F release");
            println!(
                "C4_SLICE2_CONTINUATION {}",
                serde_json::json!({
                    "mode": format!("{mode:?}"), "entrance": "raw_fixture", "actual_a_arms": arms_seen,
                    "actual_a_open": open_seen, "actual_a_coordinates": coordinates.len(),
                    "authenticated_abc": true, "derived_d": true, "terminal_after_f_drop": true,
                    "post_d_census": actual, "independent_post_d_census": independent,
                    "alpha_reservation": reservation_value, "stage_ledger": stage_ledger,
                    "full_correspondence_before_f_drop": true,
                    "terminal_after_f_drop_kind": "retained integrity and consumption",
                    "peak_evidence": "native retained populations plus independent source-derived temporary-lifetime upper bounds"
                })
            );
        }
    });
}

#[test]
fn c4_slice2_multiarm_actual_abcd_and_terminal_census_fit_alpha() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let (module, _, _) =
                cm::usage_linearity_handoff_v5::tests::opposite_candidate_order_fixture();
            checked_alpha_continuation(module, 2, 0);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn c4_slice2_mixed_open_closed_actual_abcd_and_terminal_census_fit_alpha() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            checked_alpha_continuation(mixed_traversal(), 1, 1);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[path = "i2p_c4_slice2_r1_tests.rs"]
mod revision;
