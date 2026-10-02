//! C3 unfinished-flow, conclusive shape, and source-site classification controls.
use super::*;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn c3_capture_wait_requeues_then_produces_selected_component() {
    let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
    let mut states = BTreeMap::from([(vec![0], OriginOccurrenceState::default())]);
    let mut pending = VecDeque::new();
    assert_eq!(capture_environment_output(None, 1).unwrap(), None);
    // The real child's slot transition and parent requeue mechanism, not an
    // artificial final-fixpoint assertion, supplies the missing output.
    let state = states.get_mut(&vec![0]).unwrap();
    let ready = OriginFlowTree::Product(Box::new([
        OriginFlowTree::NonCallable,
        OriginFlowTree::Product(Box::new([OriginFlowTree::NonCallable])),
    ]));
    let changed = merge_origin_slot_observed(
        &mut state.output,
        ready,
        &mut budget,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    if changed {
        pending.push_back(Vec::<u16>::new());
    }
    assert_eq!(pending.pop_front(), Some(vec![]));
    assert_eq!(
        capture_environment_output(states.get(&vec![0]).unwrap().output.as_ref(), 1).unwrap(),
        Some(OriginFlowTree::Product(Box::new([
            OriginFlowTree::NonCallable
        ]))),
    );
}

#[test]
fn c3_capture_available_nonproduct_and_bad_index_refuse_conclusively() {
    for ready in [
        OriginFlowTree::NonCallable,
        OriginFlowTree::Product(Box::new([])),
    ] {
        assert_eq!(
            capture_environment_output(Some(&ready), 0),
            Err(I2bOriginError::CaptureEnvironmentShapeMismatch)
        );
    }
    let ready = OriginFlowTree::Product(Box::new([OriginFlowTree::NonCallable]));
    assert_eq!(
        capture_environment_output(Some(&ready), 1),
        Err(I2bOriginError::CaptureEnvironmentShapeMismatch)
    );
    // A later shape-changing incoming value cannot repair an available slot.
    let mut slot = Some(ready);
    let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
    assert_eq!(
        merge_origin_slot_observed(
            &mut slot,
            OriginFlowTree::Product(Box::new([
                OriginFlowTree::NonCallable,
                OriginFlowTree::NonCallable,
            ])),
            &mut budget,
            &AuthorityObservationV1::disabled()
        ),
        Err(I2bOriginError::CandidateFlowShapeMismatch),
    );
    assert_eq!(
        capture_environment_output(slot.as_ref(), 1),
        Err(I2bOriginError::CaptureEnvironmentShapeMismatch)
    );
}

fn capture_fixture(index: usize, nonproduct: bool) -> (MonoCatModule, DefId) {
    let (mut module, owner) = super::super::tests::open_ordinary_indirect_origin_fixture();
    let MonoCatNode::CatEval { closure, .. } = module.graph.nodes[module.definitions[owner].root]
    else {
        panic!("ordinary root fixture");
    };
    let env = module.graph.add_node(
        if nonproduct {
            MonoCatNode::CatUnit
        } else {
            MonoCatNode::CatIdentity
        },
        crate::pcg::arena::SourceAnchor::Synthetic,
    );
    module.graph.nodes[closure] = MonoCatNode::CatCaptureAccess {
        env,
        capture_index: index,
    };
    module.callable_topology = Some(build_topology(&module).unwrap());
    (module, owner)
}

#[test]
fn c3_capture_native_replay_waits_for_real_child_or_refuses_available_shape() {
    for (index, nonproduct, accepts) in [(0, false, true), (2, false, false), (0, true, false)] {
        let (module, owner) = capture_fixture(index, nonproduct);
        let sources = super::super::tests::sources(&module, &[(owner, 0)]);
        let shadow = derive_shadow(&module, &sources).unwrap();
        let result = derive_native_ordinary_origin_replay_for_test(&module, &shadow);
        if accepts {
            let replay = result.unwrap();
            assert_eq!(replay.invocations.len(), 1);
            independently_reconstruct_native_ordinary_origin_replay(&module, &shadow, &replay)
                .unwrap();
        } else {
            assert_eq!(result, Err(I2bOriginError::CaptureEnvironmentShapeMismatch));
            assert_eq!(
                derive_ordinary_origin_replay(&module, &shadow),
                Err(I2bOriginError::CaptureEnvironmentShapeMismatch)
            );
        }
    }
}

#[test]
fn c3_native_ordinary_missing_v4_call_cannot_disable_source_site() {
    let (mut module, owner) = super::super::tests::open_ordinary_indirect_origin_fixture();
    let sources = super::super::tests::sources(&module, &[(owner, 0)]);
    let shadow = derive_shadow(&module, &sources).unwrap();
    let before = derive_native_ordinary_origin_replay_for_test(&module, &shadow).unwrap();
    assert_eq!(before.invocations.len(), 1);
    assert!(
        module
            .callable_topology
            .as_mut()
            .unwrap()
            .remove_all_call_sites_for_test()
    );
    assert_eq!(
        derive_native_ordinary_origin_replay_for_test(&module, &shadow),
        Err(I2bOriginError::MissingOrdinaryCallSite),
    );
}

#[test]
fn c3_owner_lookup_one_short_stops_before_comparator() {
    #[derive(Eq, PartialEq)]
    struct Key(u8, Rc<Cell<usize>>);
    impl PartialOrd for Key {
        fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(rhs))
        }
    }
    impl Ord for Key {
        fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
            self.1.set(self.1.get() + 1);
            self.0.cmp(&rhs.0)
        }
    }
    let comparisons = Rc::new(Cell::new(0));
    let entries = BTreeMap::from([(Key(1, comparisons.clone()), ())]);
    comparisons.set(0);
    let denied = AuthorityObservationV1::new(|work, amount| {
        assert_eq!((work, amount), (AuthorityWorkV1::Operation, 2));
        Err(
            authority_observation::AuthorityObservationFailureV1::Limit {
                resource: "C3 owner lookup",
                limit: 1,
            },
        )
    });
    assert!(transport_map_get_observed(&entries, &Key(1, comparisons.clone()), &denied).is_err());
    assert_eq!(comparisons.get(), 0);
}
