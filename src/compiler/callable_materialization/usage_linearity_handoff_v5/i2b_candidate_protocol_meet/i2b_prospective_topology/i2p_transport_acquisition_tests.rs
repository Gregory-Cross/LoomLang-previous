//! Raw reader controls: these forged rows do not assert semantic admission.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::ids::{BoundId, DefId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use crate::pcg::source_entry::{
    DeclaredSourceEntryV1, DeclaredSourceStageV1, SourceApplicationV1, SourceEntryRealizationV1,
    SourceTailTransferV1,
};
use cranelift_entity::EntityRef;
use std::cell::RefCell;
use std::rc::Rc;

fn raw() -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let a = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let b = graph.add_node(
        MonoCatNode::CatCompose { outer: a, inner: a },
        SourceAnchor::Synthetic,
    );
    let c = graph.add_node(
        MonoCatNode::CatCompose { outer: b, inner: b },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let owner = module.definitions.push(MonoCatDefinition {
        name: "raw_census_only".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: c,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    module.source_root_binders.insert(owner, BoundId::new(0));
    // The second binder key intentionally has no definition: only this header
    // length is consulted by the raw transport census.
    module
        .source_root_binders
        .insert(DefId::new(1), BoundId::new(1));
    module.source_entries.insert(
        owner,
        DeclaredSourceEntryV1 {
            source_binder: BoundId::new(0),
            parameter_binders: vec![BoundId::new(2)].into_boxed_slice(),
            root: c,
            realization: SourceEntryRealizationV1::CurriedStages,
            stages: vec![DeclaredSourceStageV1 {
                construction: b,
                helper: owner,
                applied_parameters: Vec::new().into_boxed_slice(),
            }]
            .into_boxed_slice(),
        },
    );
    module.source_entry_references.insert(a, owner);
    module.source_applications.push(SourceApplicationV1 {
        source_owner: BoundId::new(0),
        source: BoundId::new(0),
        reference: a,
        actuals: vec![a].into_boxed_slice(),
        stage_calls: vec![b].into_boxed_slice(),
    });
    module
}

fn expected() -> Extents {
    // Independent occurrence tree: c,b,a,a,b,a,a. Six edges, depth sum 10.
    Extents {
        selected: true,
        definitions: 1,
        graph_nodes: 3,
        occurrences: 7,
        child_edges: 6,
        roots: 2,
        stages: 1,
        parameters: 1,
        references: 1,
        application_calls: 1,
        bindings: 0,
        binding_uses: 0,
        ..Extents::default()
    }
}

#[derive(Default, Debug)]
struct Meter {
    work: usize,
    visits: usize,
    events: Vec<(AuthorityWorkV1, usize, bool)>,
}

fn observer(
    work_limit: usize,
    aggregate_limit: usize,
) -> (AuthorityObservationV1, Rc<RefCell<Meter>>) {
    let state = Rc::new(RefCell::new(Meter::default()));
    let captured = Rc::clone(&state);
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        let mut state = captured.borrow_mut();
        let (next_work, next_visits) = match kind {
            AuthorityWorkV1::Operation => (state.work.checked_add(amount).unwrap(), state.visits),
            AuthorityWorkV1::RecordVisit => (state.work, state.visits.checked_add(amount).unwrap()),
            _ => panic!("unexpected raw census debit: {kind:?}"),
        };
        let failure = if next_work > work_limit {
            Some(AuthorityObservationFailureV1::Limit {
                resource: "N1 test reconstruction work",
                limit: work_limit,
            })
        } else if next_work.checked_add(next_visits).unwrap() > aggregate_limit {
            Some(AuthorityObservationFailureV1::Limit {
                resource: "N1 test aggregate",
                limit: aggregate_limit,
            })
        } else {
            None
        };
        state.events.push((kind, amount, failure.is_none()));
        if let Some(failure) = failure {
            return Err(failure);
        }
        state.work = next_work;
        state.visits = next_visits;
        Ok(())
    });
    (observer, state)
}

fn roomy() -> (AuthorityObservationV1, Rc<RefCell<Meter>>) {
    observer(usize::MAX, usize::MAX)
}

// Independent P0 schedule from allocated node operands, including unreachable
// rows. No query or observed meter totals supply these expected debits.
fn p0_prefix(module: &MonoCatModule, reverse: bool) -> Vec<(AuthorityWorkV1, usize, bool)> {
    use AuthorityWorkV1::{Operation as W, RecordVisit as V};
    let mut nodes: Vec<_> = module.graph.nodes.values().collect();
    if reverse {
        nodes.reverse();
    }
    let mut events = Vec::new();
    for node in nodes {
        events.extend([(V, 1, true), (W, 2, true)]);
        if matches!(node, MonoCatNode::CatConstant(_)) {
            events.push((W, 1, true));
        }
    }
    events
}

fn p0_cost(module: &MonoCatModule) -> (usize, usize) {
    let nodes = module.graph.nodes.len();
    let constants = module
        .graph
        .nodes
        .values()
        .filter(|node| matches!(node, MonoCatNode::CatConstant(_)))
        .count();
    (2 * nodes + constants, nodes)
}

fn third_growth_prefix(
    module: &MonoCatModule,
    reverse: bool,
) -> Vec<(AuthorityWorkV1, usize, bool)> {
    use AuthorityWorkV1::{Operation as W, RecordVisit as V};
    // raw() has no origin slots and no source context: C2's origin loop and
    // authority-only definition scan issue no events. P0 visits every arena row
    // before the selected occurrence walk.
    // Existing enclosing work is spent on the very same shared handle.
    let mut events = vec![(W, 7, true), (V, 5, true), (W, 32, true)];
    events.extend(p0_prefix(module, reverse));
    events.extend([
        (V, 2, true),
        (W, 8, true),
        (W, 16, true),
        (W, 1, true),
        (V, 1, true),
        (W, 32, true),
        (W, 16, true),
        (W, 1, true),
        (V, 4, true),
        (W, 8, true),
    ]);
    if reverse {
        events.push((W, 9, true));
    }
    events.extend([(V, 1, true), (W, 32, true), (W, 16, true)]);
    events
}

#[test]
fn n1_transport_raw_census_forward_reverse_and_unreachable_node() {
    let mut module = raw();
    assert!(!module.has_source_declaration_authority());
    assert!(module.source_definition_origins.iter().next().is_none());
    assert!(module.nested_closure_layers.is_empty());
    for reverse in [false, true] {
        let (obs, meter) = roomy();
        assert_eq!(
            query(
                &module,
                reverse,
                0,
                Allowance {
                    scratch_bytes: 6 * size_of::<PendingFrame>()
                },
                &obs
            )
            .unwrap(),
            expected()
        );
        assert_eq!(
            (meter.borrow().work, meter.borrow().visits),
            (
                p0_cost(&module).0 + if reverse { 393 } else { 366 },
                23 + p0_cost(&module).1
            )
        );
        assert_eq!(obs.failure(), None);
    }
    module
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let mut independent = expected();
    independent.graph_nodes = 4;
    let (obs, meter) = roomy();
    assert_eq!(
        query(
            &module,
            false,
            0,
            Allowance {
                scratch_bytes: 6 * size_of::<PendingFrame>()
            },
            &obs
        )
        .unwrap(),
        independent
    );
    assert_eq!(
        (meter.borrow().work, meter.borrow().visits),
        (366 + p0_cost(&module).0, 23 + p0_cost(&module).1)
    );
}

#[test]
fn n1_transport_third_growth_work_and_aggregate_preserve_spent_prefix() {
    use AuthorityWorkV1::{Operation as W, RecordVisit as V};
    let module = raw();
    let source_before = format!("{module:?}");
    for reverse in [false, true] {
        for aggregate in [false, true] {
            for exact in [false, true] {
                // W7/V5 are prior enclosing charges. The selected walk reaches
                // third growth at W/V=162/8 forward or 171/8 reverse, after P0.
                // The intended next W remains the third-growth copy charge 3.
                let (p0_work, p0_visits) = p0_cost(&module);
                let prefix_work = 7 + p0_work + if reverse { 171 } else { 162 };
                let prefix_visits = 5 + p0_visits + 8;
                let local_exact = if aggregate {
                    12 + p0_work + p0_visits + if reverse { 182 } else { 173 }
                } else {
                    7 + p0_work + if reverse { 174 } else { 165 }
                };
                let limit = local_exact - usize::from(!exact);
                let resource = if aggregate {
                    "N1 test aggregate"
                } else {
                    "N1 test reconstruction work"
                };
                let (obs, meter) = observer(
                    if aggregate { usize::MAX } else { limit },
                    if aggregate { limit } else { usize::MAX },
                );
                obs.charge(W, 7).unwrap();
                obs.charge(V, 5).unwrap();
                let error = query(
                    &module,
                    reverse,
                    0,
                    Allowance {
                        scratch_bytes: 6 * size_of::<PendingFrame>(),
                    },
                    &obs,
                )
                .unwrap_err();
                assert_eq!(
                    error,
                    Error::Observed(I2paErrorV1::ResourceLimitExceeded { resource, limit })
                );
                assert_eq!(
                    obs.failure(),
                    Some(AuthorityObservationFailureV1::Limit { resource, limit })
                );
                let mut events = third_growth_prefix(&module, reverse);
                let (spent_work, spent_visits) = if !exact {
                    events.push((W, 3, false));
                    (prefix_work, prefix_visits)
                } else if aggregate {
                    events.extend([(W, 3, true), (V, 4, false)]);
                    (prefix_work + 3, prefix_visits)
                } else {
                    events.extend([(W, 3, true), (V, 4, true), (W, 8, false)]);
                    (prefix_work + 3, prefix_visits + 4)
                };
                assert_eq!(meter.borrow().events, events);
                assert_eq!(
                    (meter.borrow().work, meter.borrow().visits),
                    (spent_work, spent_visits)
                );
                // Failure latches and neither resets spent work nor invokes the callback again.
                assert!(obs.charge(W, 1).is_err());
                assert_eq!(meter.borrow().events, events);
                assert_eq!(format!("{module:?}"), source_before);
            }
        }
    }
}

#[test]
fn n1_transport_scratch_exact_one_short_initial_and_retained_requery() {
    let module = raw();
    let source_before = format!("{module:?}");
    let f = size_of::<PendingFrame>();
    for reverse in [false, true] {
        for retained in [0, 37] {
            for exact in [false, true] {
                let (obs, meter) = roomy();
                let allowance = Allowance {
                    scratch_bytes: retained + 6 * f - usize::from(!exact),
                };
                let result = query(&module, reverse, retained, allowance, &obs);
                if exact {
                    assert_eq!(result.unwrap(), expected());
                    assert_eq!(
                        (meter.borrow().work, meter.borrow().visits),
                        (
                            p0_cost(&module).0 + if reverse { 393 } else { 366 },
                            23 + p0_cost(&module).1
                        )
                    );
                } else {
                    assert_eq!(result, Err(Error::ScratchAllowance));
                    assert_eq!(
                        (meter.borrow().work, meter.borrow().visits),
                        (
                            p0_cost(&module).0 + if reverse { 171 } else { 162 },
                            8 + p0_cost(&module).1
                        )
                    );
                    // The third growth's W3 copy/allocation precharge was never issued.
                    let mut prefix = third_growth_prefix(&module, reverse);
                    prefix.drain(..2);
                    assert_eq!(meter.borrow().events, prefix);
                }
                assert_eq!(obs.failure(), None);
                assert_eq!(format!("{module:?}"), source_before);
            }
        }
    }
}

#[test]
fn n1_transport_missing_ids_and_excess_child_ordinal_refuse_exactly() {
    for missing_root in [false, true] {
        let mut module = raw();
        let invalid = MonoCatId::new(3); // N=3: checked arena lookup must refuse.
        if missing_root {
            module.definitions[DefId::new(0)].root = invalid;
        } else {
            module.graph.nodes[MonoCatId::new(2)] = MonoCatNode::CatCompose {
                outer: invalid,
                inner: MonoCatId::new(0),
            };
        }
        let before = format!("{module:?}");
        let (obs, _) = roomy();
        assert_eq!(
            query(
                &module,
                false,
                0,
                Allowance {
                    scratch_bytes: 4096
                },
                &obs
            ),
            Err(Error::MissingObject)
        );
        assert_eq!(obs.failure(), None);
        assert_eq!(format!("{module:?}"), before);
    }
    let mut module = raw();
    module.graph.nodes[MonoCatId::new(2)] = MonoCatNode::CatEval {
        closure: MonoCatId::new(0),
        arguments: vec![MonoCatId::new(0); 65_536].into_iter().collect(),
    };
    let (obs, meter) = roomy();
    assert_eq!(
        query(
            &module,
            false,
            0,
            Allowance {
                scratch_bytes: 4096
            },
            &obs
        ),
        Err(Error::ExtentMismatch)
    );
    assert_eq!(
        (meter.borrow().work, meter.borrow().visits),
        (89 + p0_cost(&module).0, 3 + p0_cost(&module).1)
    );
    assert_eq!(obs.failure(), None);
}

#[test]
fn n1_transport_path_and_occurrence_limits_preserve_source() {
    // Parent communicated post-snapshot correction: these finite exhaustion
    // paths now return Error::TransportLimit rather than ExtentMismatch.
    for cycle in [false, true] {
        let mut module = raw();
        if cycle {
            module.graph.nodes[MonoCatId::new(2)] = MonoCatNode::RcInc {
                value: MonoCatId::new(2),
                cascade: None,
            };
        } else {
            let mut graph = MonoCatGraph::new();
            let mut root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            for _ in 0..4096 {
                root = graph.add_node(
                    MonoCatNode::RcInc {
                        value: root,
                        cascade: None,
                    },
                    SourceAnchor::Synthetic,
                );
            }
            module.graph = graph;
            module.definitions[DefId::new(0)].root = root;
        }
        let before = format!("{module:?}");
        for reverse in [false, true] {
            let (obs, meter) = roomy();
            assert_eq!(
                query(
                    &module,
                    reverse,
                    0,
                    Allowance {
                        scratch_bytes: 4096
                    },
                    &obs
                ),
                Err(Error::TransportLimit {
                    resource: "N1 transport census paths",
                    limit: 16_777_216,
                })
            );
            // Occurrence 4097 at depth4096 crosses twice sum(depth):
            // 4096*4097=16,781,312. Only the preceding 4096 edges were appended.
            assert_eq!(
                (meter.borrow().work, meter.borrow().visits),
                (
                    p0_cost(&module).0 + if reverse { 217177 } else { 213081 },
                    12291 + p0_cost(&module).1
                )
            );
            assert_eq!(obs.failure(), None);
            assert_eq!(format!("{module:?}"), before);
        }
    }
    let mut module = raw();
    let mut graph = MonoCatGraph::new();
    let mut root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    for _ in 0..16 {
        root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: root,
                inner: root,
            },
            SourceAnchor::Synthetic,
        );
    }
    module.graph = graph;
    module.definitions[DefId::new(0)].root = root;
    let before = format!("{module:?}");
    let (obs, _) = roomy();
    assert_eq!(
        query(
            &module,
            false,
            0,
            Allowance {
                scratch_bytes: 4096
            },
            &obs
        ),
        Err(Error::TransportLimit {
            resource: "N1 transport census occurrences",
            limit: 65_536,
        })
    );
    assert_eq!(obs.failure(), None);
    assert_eq!(format!("{module:?}"), before);
}

#[test]
fn n1_transport_selected_zero_output_operands_and_empty_selection() {
    let mut module = raw();
    module.source_entries.clear();
    module.source_entry_references.clear();
    module.source_applications.clear();
    module.source_tail_transfers.push(SourceTailTransferV1 {
        source_owner: BoundId::new(0),
        source: BoundId::new(0),
        target: BoundId::new(0),
        actuals: Vec::new().into_boxed_slice(),
        transfer: MonoCatId::new(0),
    });
    let selected = Extents {
        selected: true,
        definitions: 1,
        graph_nodes: 3,
        occurrences: 7,
        child_edges: 6,
        roots: 2,
        ..Extents::default()
    };
    let (obs, meter) = roomy();
    assert_eq!(
        query(
            &module,
            false,
            0,
            Allowance {
                scratch_bytes: 6 * size_of::<PendingFrame>()
            },
            &obs
        )
        .unwrap(),
        selected
    );
    assert_eq!(
        (meter.borrow().work, meter.borrow().visits),
        (357 + p0_cost(&module).0, 21 + p0_cost(&module).1)
    );
    // The inspected census operands give H=4*3+6+1+2+3*1=24 and K=0;
    // this checks reader operands only, not the evaluator's capped arithmetic.
    module.source_tail_transfers.clear();
    for module in [module, MonoCatModule::new(MonoCatGraph::new())] {
        let (obs, meter) = roomy();
        let expected = Extents {
            definitions: module.definitions.len(),
            graph_nodes: module.graph.nodes.len(),
            roots: module.source_root_binders.len(),
            ..Extents::default()
        };
        assert_eq!(
            query(&module, true, 0, Allowance { scratch_bytes: 0 }, &obs).unwrap(),
            expected
        );
        assert_eq!(
            (meter.borrow().work, meter.borrow().visits),
            (32 + p0_cost(&module).0, p0_cost(&module).1)
        );
        assert_eq!(obs.failure(), None);
    }
}
