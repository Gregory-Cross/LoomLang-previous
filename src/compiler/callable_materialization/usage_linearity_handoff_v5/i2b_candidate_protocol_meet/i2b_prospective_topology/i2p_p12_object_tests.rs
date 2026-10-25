//! Source-bound proposed controls. All native selections are NOT RUN.
//! Diagnostic funding is logical-only; it closes no backend/capacity gate.
use super::*;

#[test]
fn s4_p12_object_ordinary_funding_hold() {
    let permit = FundingPermit {
        #[cfg(all(test, loom_c4_m2_link))]
        diagnostic_only: false,
    };
    let observer = AuthorityObservationV1::disabled();
    let meter = Meter {
        permit: &permit,
        observer: &observer,
    };
    assert!(matches!(
        meter.logical("p12 entry", 1),
        Err(Error::FundingHeld)
    ));
}

#[test]
fn s4_p12_object_layout_observation() {
    println!(
        "P12_OBJECT_LAYOUTS cfg_test=1 cfg_link={} unlinked={} values={:?}",
        u8::from(cfg!(loom_c4_m2_link)),
        cfg!(loom_c4_m2_unlinked),
        P12_OBJECT_LAYOUTS
    );
}

#[cfg(all(test, loom_c4_m2_link))]
mod diagnostic {
    use super::*;
    use super::super::super::{DiagnosticLayoutsV1};
    use super::super::super::super::SelectedProfile;
    use super::super::super::super::super::super::semantically_typed_fixture;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    use crate::pcg::arena::{MonoCatGraph,SourceAnchor};
    use crate::pcg::module::{MonoCatDefinition,DefinitionKind};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::callable_signature::{CallableEntrySignature,OwnershipConvention,SemanticMorphismSignature};
    use cranelift_entity::EntityRef;
    use std::cell::Cell;
    use std::rc::Rc;

    fn fixture(width: usize, sum: bool) -> (SemanticallyTypedMonoCatProgram, DefId, MonoCatId) {
        fixture_signature(width, sum, true)
    }

    fn fixture_signature(
        width: usize,
        sum: bool,
        signed: bool,
    ) -> (SemanticallyTypedMonoCatProgram, DefId, MonoCatId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut m = MonoCatModule::new(graph);
        let unit = m.callable_signatures.objects.push(SemanticObject::Unit);
        let p = m.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: m.callable_signatures.pure_effects,
        });
        let callable = m
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(p));
        let scalar = m.callable_signatures.objects.push(SemanticObject::I64);
        let object = if width == 0 {
            unit
        } else if sum || width == 1 {
            let fields = std::iter::once(callable)
                .chain(std::iter::repeat_n(scalar, width - 1))
                .collect();
            m.callable_signatures.objects.push(if sum {
                SemanticObject::Sum(fields)
            } else {
                SemanticObject::Product(fields)
            })
        } else {
            // Native multi-parameter convention: left-nested binary Products.
            let mut tuple = callable;
            for _ in 1..width {
                tuple = m.callable_signatures.objects.push(SemanticObject::Product(
                    [tuple, scalar].into_iter().collect(),
                ));
            }
            tuple
        };
        let signature = m.callable_signatures.declare(CallableEntrySignature {
            domain: object,
            codomain: object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: m.callable_signatures.pure_effects,
        });
        let owner = m.definitions.push(MonoCatDefinition {
            name: "p12.raw-before-typing".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: if width == 0 {
                0
            } else if sum {
                1
            } else {
                u16::try_from(width).unwrap()
            },
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        m.callable_signatures.by_definition[owner] = Some(signature);
        m.callable_signatures.outputs_by_definition[owner] = Some(object);
        if signed {
            m.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: object,
                target: object,
            });
        }
        // Raw fields are complete before the real existing fixture boundary.
        // A refusal here fails this test; it is never a provider positive.
        (semantically_typed_fixture(m), owner, root)
    }
    fn mode(owner: DefId) -> PrivateI2paSourceModeV1 {
        PrivateI2paSourceModeV1::Fixture([(owner, 1)].into_iter().collect())
    }
    fn boundary(
        name: &'static str,
        limit: usize,
    ) -> (AuthorityObservationV1, Rc<Cell<[usize; 4]>>) {
        // [accepted aggregate, target attempts, denied amount, target prefix].
        let c = Rc::new(Cell::new([0; 4]));
        let x = c.clone();
        let active = Rc::new(Cell::new(false));
        let a = active.clone();
        let b = active.clone();
        let observer = AuthorityObservationV1::new(move |_work, amount| {
            let mut s = x.get();
            if a.get() {
                s[1] += 1;
                s[3] = s[0];
                if amount > limit {
                    s[2] = amount;
                    x.set(s);
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "p12 target",
                        limit,
                    });
                }
            }
            s[0] = s[0].checked_add(amount).unwrap();
            x.set(s);
            Ok(())
        })
        .with_operation_boundary(move |current, after| b.set(current == name && !after));
        (observer, c)
    }
    fn protocol_unit_unit() -> Vec<u8> {
        // Hand-framed native-format expected bytes, not a native identity/mint.
        let mut out = b"LOOM\0CALLABLE_SEMANTIC_PROTOCOL\0V1".to_vec();
        out.push(1);
        let mut unit = b"LOOM\0SEMANTIC_OBJECT\0V1".to_vec();
        unit.push(1);
        for _ in 0..2 {
            out.extend_from_slice(&(unit.len() as u64).to_le_bytes());
            out.extend_from_slice(&unit);
        }
        out
    }

    #[test]
    fn s4_p12_object_wide_p1_p2_full_shape_and_native_bytes() {
        let (typed, owner, root) = fixture(101, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let observer = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &observer,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &observer)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        for request in [
            Request::P1 { owner, root },
            Request::P2 { owner, node: root },
        ] {
            let result = produce(&source, request, &meter).unwrap();
            assert_eq!(result.arena.nodes.len(), 201);
            assert_eq!(result.arena.edges.len(), 200);
            assert_eq!(result.arena.initialized.nodes, 201);
            assert_eq!(result.arena.initialized.edges, 200);
            assert_eq!(result.arena.initialized.path_words, 10_100);
            for i in 0..100 {
                let node = &result.arena.nodes[i];
                assert_eq!(node.tag, Tag::Product);
                assert_eq!(node.path.as_ref(), vec![0; i].as_slice());
                assert_eq!((node.first_edge, node.edge_count), (2 * i, 2));
                assert_eq!(result.arena.edges[2 * i], i + 1);
                assert_eq!(result.arena.edges[2 * i + 1], 200 - i);
            }
            let callable = &result.arena.nodes[100];
            assert_eq!(callable.tag, Tag::Callable);
            assert_eq!(callable.path.as_ref(), vec![0; 100].as_slice());
            assert_eq!(callable.bytes, protocol_unit_unit());
            for i in 0..100 {
                let scalar = &result.arena.nodes[101 + i];
                let mut path = vec![0; 99 - i];
                path.push(1);
                assert_eq!(scalar.tag, Tag::NonCallable);
                assert_eq!(scalar.path.as_ref(), path.as_slice());
                assert!(scalar.bytes.is_empty());
            }
            let result = consume(&source, request, result, &meter).unwrap();
            assert_eq!(result.arena.nodes.len(), 201);
        }
        let selected = producer_select(&source, Request::P1 { owner, root }, &meter).unwrap();
        let o = match selected {
            Selected::Object(o) => o,
            _ => panic!("object"),
        };
        // Actual shared helper: 201 Visits plus 100 Product Finishes.
        assert!(
            CandidateFlowTree::from_object_open_with_work_limit(source.module(), o, 301).is_ok()
        );
        assert!(matches!(
            CandidateFlowTree::from_object_open_with_work_limit(source.module(), o, 300),
            Err(CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 300 })
        ));
    }

    #[test]
    fn s4_p12_object_returned_arena_capacity_observation() {
        fn observe(width: usize, seam: &str, value: &ProviderObject<'_, '_>) {
            let arena = &value.arena;
            let node_len = arena.nodes.len();
            let node_capacity = arena.nodes.capacity();
            let edge_len = arena.edges.len();
            let edge_capacity = arena.edges.capacity();
            // Diagnostic scratch in node order; it is not a returned-arena owner.
            let box_path_lengths: Vec<usize> =
                arena.nodes.iter().map(|node| node.path.len()).collect();
            let path_words = box_path_lengths
                .iter()
                .try_fold(0usize, |total, &length| total.checked_add(length))
                .expect("returned arena path-word total overflow");
            assert!(node_capacity >= node_len);
            assert!(edge_capacity >= edge_len);
            assert_eq!(arena.initialized.nodes, node_len);
            assert_eq!(arena.initialized.edges, edge_len);
            assert_eq!(arena.initialized.path_words, path_words);
            let role = match value.request {
                Request::P1 { .. } => "P1",
                Request::P2 { .. } => "P2",
            };
            // These observations do not price allocation, transient peaks or funding.
            println!(
                concat!(
                    "P12_RETURNED_ARENA_CAPACITY cfg_test=1 cfg_link={} unlinked={} ",
                    "fixture=product_chain width={} role={} seam={} request={:?} ",
                    "nodes_type=Vec<Node> node_len={} node_capacity={} ",
                    "edges_type=Vec<usize> edge_len={} edge_capacity={} ",
                    "paths_type=Box<[usize]> box_path_lengths={:?} path_words={} ",
                    "initialized_nodes={} initialized_edges={} initialized_path_words={}"
                ),
                u8::from(cfg!(loom_c4_m2_link)),
                cfg!(loom_c4_m2_unlinked),
                width,
                role,
                seam,
                value.request,
                node_len,
                node_capacity,
                edge_len,
                edge_capacity,
                box_path_lengths,
                path_words,
                arena.initialized.nodes,
                arena.initialized.edges,
                arena.initialized.path_words
            );
        }

        for width in [4usize, 101usize] {
            let (typed, owner, root) = fixture(width, false);
            let source_mode = mode(owner);
            let profile = SelectedProfile::default();
            let layouts = DiagnosticLayoutsV1::new();
            let permit = FundingPermit::diagnostic();
            let observer = AuthorityObservationV1::disabled();
            let meter = Meter {
                permit: &permit,
                observer: &observer,
            };
            let anchor = layouts
                .context(&profile, EntryDerivationModeV1::Baseline, &observer)
                .unwrap();
            let source =
                ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter)
                    .unwrap();
            for request in [
                Request::P1 { owner, root },
                Request::P2 { owner, node: root },
            ] {
                let produced = produce(&source, request, &meter).unwrap();
                assert!(std::ptr::eq(&source, produced.source));
                assert_eq!(produced.request, request);
                observe(width, "produce", &produced);
                let consumed = consume(&source, request, produced, &meter).unwrap();
                assert!(std::ptr::eq(&source, consumed.source));
                assert_eq!(consumed.request, request);
                observe(width, "consume", &consumed);
            }
        }
    }

    #[test]
    fn s4_p12_object_finite_saturated_missing_and_checked_arithmetic() {
        let (typed, owner, root) = fixture(101, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let observer = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &observer,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &observer)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        let selected = producer_select(&source, Request::P1 { owner, root }, &meter).unwrap();
        let e = HelperEnvelope::derive(&source, selected).unwrap();
        assert_eq!(e.branch, Branch::Finite);
        assert_eq!((e.visits, e.dispatch, e.scheduled), (201, 402, 200));
        let e =
            HelperEnvelope::derive(&source, Selected::Object(SemanticObjectId::new(999))).unwrap();
        assert_eq!(e.branch, Branch::Saturated);
        assert_eq!(e.dispatch, 1_048_577);
        assert!(e.logical_units().unwrap() > 0);
        assert!(matches!(mul(usize::MAX, 2), Err(Error::Arithmetic(_))));
        let e = HelperEnvelope::derive(&source, Selected::NonCallable).unwrap();
        assert_eq!(e.branch, Branch::NoInvocation);
    }

    #[test]
    fn s4_p12_object_bulk_denial_and_converter_one_short() {
        let (typed, owner, root) = fixture(101, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let initial = AuthorityObservationV1::disabled();
        let initial_meter = Meter {
            permit: &permit,
            observer: &initial,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &initial)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &initial_meter)
                .unwrap();
        let request = Request::P1 { owner, root };
        let selected = producer_select(&source, request, &initial_meter).unwrap();
        let bulk = HelperEnvelope::derive(&source, selected)
            .unwrap()
            .logical_units()
            .unwrap();
        for (name, price) in [
            ("p12 helper complete logical bulk", bulk),
            ("p12 converter root and all-exit entitlement", 8),
            ("p12 private provider transfer and disposal", 8),
        ] {
            assert!(price > 0);
            for limit in [price, price - 1] {
                let (obs, c) = boundary(name, limit);
                let meter = Meter {
                    permit: &permit,
                    observer: &obs,
                };
                let result = produce(&source, request, &meter);
                assert_eq!(c.get()[1], 1);
                if limit == price {
                    assert!(result.is_ok());
                } else {
                    assert!(result.is_err());
                    assert_eq!(c.get()[2], price);
                    assert_eq!(c.get()[0], c.get()[3]);
                }
            }
        }
    }

    #[test]
    fn s4_p12_object_encoder_and_late_comparison_one_short() {
        let (typed, owner, root) = fixture(1, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let obs = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &obs,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        let request = Request::P1 { owner, root };
        let length = protocol_unit_unit().len();
        for (name, price) in [
            (
                "p12 expected byte capacity and all-exit entitlement",
                length + 4,
            ),
            ("p12 full protocol comparison", length * 2),
        ] {
            for limit in [price, price - 1] {
                let (obs, c) = boundary(name, limit);
                let meter = Meter {
                    permit: &permit,
                    observer: &obs,
                };
                let result = produce(&source, request, &meter);
                if limit == price {
                    assert!(result.is_ok());
                } else {
                    assert!(result.is_err());
                    assert_eq!(c.get()[2], price);
                    assert_eq!(c.get()[0], c.get()[3]);
                }
                assert!(c.get()[1] > 0);
            }
        }
    }

    #[test]
    fn s4_p12_object_coherent_deletion_order_and_surplus() {
        let (typed, owner, root) = fixture(4, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let obs = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &obs,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        let request = Request::P1 { owner, root };
        let mut deleted = produce(&source, request, &meter).unwrap();
        // Remove the root's last scalar, retaining a coherent left subtree.
        let removed_slot =
            deleted.arena.nodes[0].first_edge + deleted.arena.nodes[0].edge_count - 1;
        let removed_node = deleted.arena.edges.remove(removed_slot);
        assert_eq!(removed_node, deleted.arena.nodes.len() - 1);
        deleted.arena.nodes.pop();
        deleted.arena.nodes[0].edge_count -= 1;
        for node in deleted.arena.nodes.iter_mut().skip(1) {
            assert!(node.first_edge > removed_slot);
            node.first_edge -= 1;
        }
        let mut next_edge = 0;
        for node in &deleted.arena.nodes {
            assert_eq!(node.first_edge, next_edge);
            next_edge += node.edge_count;
        }
        assert_eq!(next_edge, deleted.arena.edges.len());
        assert!(
            deleted
                .arena
                .edges
                .iter()
                .all(|&child| child < deleted.arena.nodes.len())
        );
        // Recompute all attacker-controlled initialized markers coherently.
        deleted.arena.initialized = Initialized {
            nodes: deleted.arena.nodes.len(),
            edges: deleted.arena.edges.len(),
            path_words: deleted.arena.nodes.iter().map(|n| n.path.len()).sum(),
        };
        assert!(matches!(
            consume(&source, request, deleted, &meter),
            Err(Error::Shape)
        ));
        let mut empty = produce(&source, request, &meter).unwrap();
        empty.arena.nodes.clear();
        empty.arena.edges.clear();
        empty.arena.initialized = Initialized {
            nodes: 0,
            edges: 0,
            path_words: 0,
        };
        assert!(matches!(
            consume(&source, request, empty, &meter),
            Err(Error::Shape)
        ));
        let mut swapped = produce(&source, request, &meter).unwrap();
        swapped.arena.edges.swap(0, 1);
        assert!(matches!(
            consume(&source, request, swapped, &meter),
            Err(Error::Shape)
        ));
        let mut surplus = produce(&source, request, &meter).unwrap();
        surplus.arena.edges.push(0);
        surplus.arena.initialized.edges = surplus.arena.edges.len();
        assert!(matches!(
            consume(&source, request, surplus, &meter),
            Err(Error::Shape)
        ));
        let mut duplicate = produce(&source, request, &meter).unwrap();
        duplicate.arena.edges[1] = duplicate.arena.edges[0];
        assert!(matches!(
            consume(&source, request, duplicate, &meter),
            Err(Error::Shape)
        ));
    }

    #[test]
    fn s4_p12_object_foreign_source_and_role_swap() {
        let (typed, owner, root) = fixture(2, false);
        let (foreign, _, _) = fixture(2, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let obs = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &obs,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let other_anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        let other =
            ProtectedSource::from_native(&foreign, &source_mode, other_anchor, usize::MAX, &meter)
                .unwrap();
        let p1 = Request::P1 { owner, root };
        let result = produce(&source, p1, &meter).unwrap();
        assert!(matches!(
            consume(&other, p1, result, &meter),
            Err(Error::Association)
        ));
        let mut result = produce(&source, p1, &meter).unwrap();
        result.request = Request::P2 { owner, node: root };
        assert!(matches!(
            consume(&source, p1, result, &meter),
            Err(Error::Association)
        ));
        assert!(matches!(
            produce(
                &source,
                Request::P1 {
                    owner,
                    root: MonoCatId::new(999)
                },
                &meter
            ),
            Err(Error::Role)
        ));
    }

    #[test]
    fn s4_p12_object_sum_repetitions_and_source_only_encoder() {
        let (typed, owner, root) = fixture(5, true);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let obs = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &obs,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let mut source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        assert_eq!(
            (source.associated.metadata.f, source.associated.metadata.fp),
            (5, 0)
        );
        let request = Request::P1 { owner, root };
        let result = produce(&source, request, &meter).unwrap();
        assert_eq!(result.arena.nodes[0].tag, Tag::Sum);
        assert_eq!(result.arena.nodes.len(), 6);
        drop(result);
        // Corrupt compared producer data, not source or expected data. The
        // independent encoder is unchanged and the fresh full-byte check fails.
        let native = source
            .shadow
            .semantic
            .protocols
            .get_mut(&CallableEntrySignatureId::new(0))
            .unwrap();
        native.0.bytes[0] ^= 0xff;
        assert!(matches!(
            produce(&source, request, &meter),
            Err(Error::Shape)
        ));
    }

    #[test]
    fn s4_p12_object_domain_fallback_and_no_target() {
        let (typed, owner, root) = fixture_signature(2, false, false);
        let source_mode = mode(owner);
        let profile = SelectedProfile::default();
        let layouts = DiagnosticLayoutsV1::new();
        let permit = FundingPermit::diagnostic();
        let obs = AuthorityObservationV1::disabled();
        let meter = Meter {
            permit: &permit,
            observer: &obs,
        };
        let anchor = layouts
            .context(&profile, EntryDerivationModeV1::Baseline, &obs)
            .unwrap();
        let source =
            ProtectedSource::from_native(&typed, &source_mode, anchor, usize::MAX, &meter).unwrap();
        let p1 = produce(&source, Request::P1 { owner, root }, &meter).unwrap();
        assert_eq!(p1.arena.nodes.len(), 3);
        let p2 = produce(&source, Request::P2 { owner, node: root }, &meter).unwrap();
        assert_eq!(p2.arena.nodes.len(), 1);
        assert_eq!(p2.arena.nodes[0].tag, Tag::NonCallable);
        assert_eq!(p2.selected, Selected::NonCallable);
    }

    #[test]
    fn s4_p12_object_helper_refusal_seams_are_not_entry_positives() {
        // Raw helper-only controls, deliberately no protected provider result.
        let mut m = MonoCatModule::new(MonoCatGraph::new());
        assert!(matches!(
            CandidateFlowTree::from_object_open(&m, SemanticObjectId::new(0)),
            Err(CallableMaterializationError::MissingSemanticObject(_))
        ));
        let reserved = m.callable_signatures.reserve_anonymous();
        let callable = m
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(reserved));
        assert!(matches!(
            CandidateFlowTree::from_object_open(&m, callable),
            Err(CallableMaterializationError::MissingProtocol(_))
        ));
        let cycle_id = SemanticObjectId::new(m.callable_signatures.objects.len());
        let cycle = m
            .callable_signatures
            .objects
            .push(SemanticObject::Product([cycle_id].into_iter().collect()));
        assert!(
            matches!(CandidateFlowTree::from_object_open(&m,cycle),Err(CallableMaterializationError::RecursiveCandidateSemanticShape{object})if object==cycle)
        );
        let mut deep = m.callable_signatures.objects.push(SemanticObject::Unit);
        for _ in 0..257 {
            deep = m
                .callable_signatures
                .objects
                .push(SemanticObject::Product([deep].into_iter().collect()));
        }
        assert!(matches!(
            CandidateFlowTree::from_object_open(&m, deep),
            Err(CallableMaterializationError::CandidateFlowDepthExceeded { budget: 256 })
        ));
        assert!(matches!(
            CandidateFlowTree::from_object_open_with_work_limit(&m, SemanticObjectId::new(9999), 0),
            Err(CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 0 })
        ));
    }
}
