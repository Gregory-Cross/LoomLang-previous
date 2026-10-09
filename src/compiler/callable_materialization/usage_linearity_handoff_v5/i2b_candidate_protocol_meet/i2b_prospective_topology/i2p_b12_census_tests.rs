//! B12 acquisition/finalization controls; transport insertion hooks are owned
//! by source_entry_transport::c3_seed_tests. Every fixture uses real acquisition.

use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use crate::compiler::semantic_signature;
use crate::compiler::source_entry_transport::TransportSeedKind;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_topology::{CallableCandidateKnowledge, CallableEdge};
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

type Event = (AuthorityWorkV1, usize);
const ALLOWANCE: Allowance = Allowance {
    scratch_bytes: 8 * 1024 * 1024,
};
const BUDGET_RESOURCE: &str = "C3 B12 finalize control";
const INTERNAL_LET: &str = concat!(
    "fn{main, {}, recur{10, 2}}\n",
    "fn{recur, {a, n}, ",
    "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n",
);

#[derive(Default)]
struct Trace {
    attempted: Vec<Event>,
    accepted: Vec<Event>,
}

fn observed(
    budget: Option<(AuthorityWorkV1, usize)>,
) -> (AuthorityObservationV1, Rc<RefCell<Trace>>) {
    let trace = Rc::new(RefCell::new(Trace::default()));
    let callback_trace = Rc::clone(&trace);
    let mut used = 0usize;
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut trace = callback_trace.borrow_mut();
        trace.attempted.push((work, amount));
        if let Some((priced, limit)) = budget {
            if work == priced {
                let next = used
                    .checked_add(amount)
                    .expect("bounded control arithmetic");
                if next > limit {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: BUDGET_RESOURCE,
                        limit,
                    });
                }
                used = next;
            }
        }
        trace.accepted.push((work, amount));
        Ok(())
    });
    (observer, trace)
}

fn source_fixture() -> MonoCatModule {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "loom_c3_b12_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory).unwrap();
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, INTERNAL_LET).unwrap();
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let linked = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .unwrap();
    let typed = semantic_signature::derive(EvidenceErasedMonoCatProgram::validate(linked).unwrap())
        .unwrap();
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(typed.module()).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), INTERNAL_LET.as_bytes());
    let mut module = typed.module().clone();
    assert!(module.callable_topology.is_none());
    module.callable_topology =
        Some(crate::compiler::callable_materialization::build_topology_for_test(&module).unwrap());
    module
}

fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("c3-b12-controls".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn raw_mode(module: &MonoCatModule) -> PrivateI2paSourceModeV1 {
    assert!(!module.has_source_declaration_authority());
    PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(i, id)| (id, u32::try_from(i + 1).unwrap()))
            .collect(),
    )
}

fn selected<'a>(
    module: &'a MonoCatModule,
    mode: &'a PrivateI2paSourceModeV1,
    original: Option<&'a CallableTopology>,
    profile: &'a crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile,
) -> Acquired<'a> {
    super::super::acquire_selected(
        module,
        original,
        mode,
        &AuthorityObservationV1::disabled(),
        ALLOWANCE,
        false,
        profile,
    )
    .unwrap()
}

// Independent owning-field census. This does not call query_source, resident,
// acquisition_extents or storage_bound to derive its expected operand.
fn source_records(module: &MonoCatModule) -> usize {
    let entries = module
        .source_entries
        .values()
        .map(|entry| {
            1 + entry.parameter_binders.len()
                + entry
                    .stages
                    .iter()
                    .map(|stage| 1 + stage.applied_parameters.len())
                    .sum::<usize>()
        })
        .sum::<usize>();
    let applications = module
        .source_applications
        .iter()
        .map(|row| 1 + row.actuals.len() + row.stage_calls.len())
        .sum::<usize>();
    let bindings = module
        .generated_let_bindings
        .iter()
        .map(|row| 1 + row.uses.len())
        .sum::<usize>();
    let origins = module
        .source_definition_origins
        .values()
        .filter_map(Option::as_ref)
        .map(|origin| {
            1 + origin
                .bound()
                .generated_form_census()
                .lambda_parameters()
                .len()
        })
        .sum::<usize>();
    let tails = module
        .source_tail_transfers
        .iter()
        .map(|row| 1 + row.actuals.len())
        .sum::<usize>();
    let iterate = module
        .iterate_semantic_authorities
        .values()
        .filter_map(Option::as_ref)
        .map(|row| 9 + row.capture_prefix().len())
        .sum::<usize>();
    module.definitions.len()
        + module.source_root_binders.len()
        + entries
        + module.source_entry_references.len()
        + applications
        + bindings
        + module.nested_closure_layers.len()
        + origins
        + tails
        + module.graph.nodes.len()
        + module.callable_signatures.objects.len()
        + module.callable_signatures.entries.len()
        + module.callable_signatures.effects.len()
        + module
            .node_semantic_signatures
            .values()
            .filter(|slot| slot.is_some())
            .count()
        + iterate
        + module
            .projection_bodies
            .records()
            .map(|n| 1 + n)
            .sum::<usize>()
        + module
            .callable_signatures
            .by_definition
            .values()
            .filter(|slot| slot.is_some())
            .count()
        + module
            .callable_signatures
            .outputs_by_definition
            .values()
            .filter(|slot| slot.is_some())
            .count()
}

fn topology_records(module: &MonoCatModule, topology: &CallableTopology) -> usize {
    let protocols = module
        .callable_signatures
        .entries
        .keys()
        .filter(|id| topology.protocol_requirement(*id).is_some())
        .count();
    let definitions = module
        .definitions
        .keys()
        .filter(|id| topology.canonical_definition_identity(*id).is_some())
        .count();
    let protocol_identities = topology.canonical_protocol_identities().count();
    let constructions = topology.constructions();
    let calls = topology.call_sites();
    let iterations = topology.iterations();
    let traversals = topology.traversal_invocations();
    let sccs = topology.recursion_sccs();
    let captures = constructions
        .values()
        .map(|row| row.ordered_logical_captures.len())
        .sum::<usize>();
    let ordinary_candidates = calls
        .values()
        .map(|row| match &row.edge {
            CallableEdge::Indirect {
                closed_candidates: Some(arms),
                ..
            } => arms.len(),
            _ => 0,
        })
        .sum::<usize>();
    let traversal_candidates = traversals
        .iter()
        .map(|row| match &row.candidates {
            CallableCandidateKnowledge::Closed { candidates } => candidates.len(),
            _ => 0,
        })
        .sum::<usize>();
    let members = sccs.values().map(|row| row.members.len()).sum::<usize>();
    let scc_keys = module
        .definitions
        .keys()
        .filter(|id| topology.scc_for_definition(*id).is_some())
        .count();
    let construction_keys = constructions
        .values()
        .map(|row| (row.owner_definition, row.value_node))
        .collect::<BTreeSet<_>>()
        .len();
    let call_keys = calls
        .values()
        .map(|row| (row.owner_definition, row.node))
        .collect::<BTreeSet<_>>()
        .len();
    let iteration_keys = iterations
        .values()
        .map(|row| (row.owner_definition, row.node))
        .collect::<BTreeSet<_>>()
        .len();
    let occurrence_keys = topology.structural_occurrences().acquisition_rows().count();
    let path_ordinals = topology
        .structural_occurrences()
        .acquisition_rows()
        .flat_map(|(_, paths)| paths.iter())
        .map(|path| path.len())
        .sum::<usize>();
    // Two stored aggregates; traversal's record and association each live.
    2 + protocols
        + definitions
        + protocol_identities
        + constructions.len()
        + calls.len()
        + iterations.len()
        + 2 * traversals.len()
        + topology.values().len()
        + sccs.len()
        + captures
        + ordinary_candidates
        + traversal_candidates
        + members
        + scc_keys
        + construction_keys
        + call_keys
        + iteration_keys
        + occurrence_keys
        + path_ordinals
}

fn expected_peak(acquired: &Acquired<'_>) -> (usize, usize, usize, usize) {
    let module = acquired.module;
    let source = source_records(module);
    assert_eq!(acquired.extents.source_records, source);
    let fixture = match acquired.mode {
        PrivateI2paSourceModeV1::Production => 0,
        PrivateI2paSourceModeV1::Fixture(map) => map.len(),
    };
    let resident = source
        + 16
        + fixture
        + topology_records(module, module.callable_topology.as_ref().unwrap())
        + acquired
            .original
            .map(|old| topology_records(module, old))
            .unwrap_or(0);
    let structural = acquired.extents.transport.b12_kinds != [0; 3];
    let d = module.definitions.len();
    // Live walk buffers: ord, trav, current, local, helpers, candidates; total.
    let walk_arrays: [usize; 7] = if structural {
        [d, d, d, d, d, d, 1]
    } else {
        [0; 7]
    };
    let walk = resident + walk_arrays.into_iter().sum::<usize>();
    // Candidates are released before the checker; the other five arrays live.
    let checker_arrays: [usize; 6] = if structural {
        [d, d, d, d, d, 1]
    } else {
        [0; 6]
    };
    let checker = if !acquired.extents.transport.selected {
        module.source_root_binders.len()
    } else {
        let mut edges = 0usize;
        for definition in module.definitions.values() {
            let mut pending = vec![definition.root];
            while let Some(node) = pending.pop() {
                module.graph.nodes[node].visit_children(|child| {
                    edges += 1;
                    pending.push(child);
                });
            }
        }
        let origins: Vec<_> = module
            .source_definition_origins
            .values()
            .filter_map(Option::as_ref)
            .collect();
        let lets = origins
            .iter()
            .map(|origin| origin.bound().generated_form_census().let_count())
            .sum::<usize>();
        let lambdas = origins
            .iter()
            .map(|origin| {
                origin
                    .bound()
                    .generated_form_census()
                    .lambda_parameters()
                    .len()
            })
            .sum::<usize>();
        let layers = origins
            .iter()
            .flat_map(|origin| origin.bound().generated_form_census().lambda_parameters())
            .map(|arity| usize::from(*arity))
            .sum::<usize>();
        let stages = module
            .source_entries
            .values()
            .map(|entry| entry.stages.len())
            .sum::<usize>();
        let parameters = module
            .source_entries
            .values()
            .map(|entry| entry.parameter_binders.len())
            .sum::<usize>();
        let calls = module
            .source_applications
            .iter()
            .map(|row| row.stage_calls.len())
            .sum::<usize>();
        let uses = module
            .generated_let_bindings
            .iter()
            .map(|row| row.uses.len())
            .sum::<usize>();
        // Existing checker owning-record census, independently counted source operands.
        4 * module.graph.nodes.len()
            + edges
            + 1
            + module.source_root_binders.len()
            + origins.len()
            + lets
            + lambdas
            + layers
            + 3 * d
            + stages
            + parameters
            + 2 * module.source_entry_references.len()
            + 3 * calls
            + 4 * module.generated_let_bindings.len()
            + 3 * uses
    };
    let seeds = if acquired.extents.transport.selected {
        module
            .source_applications
            .iter()
            .map(|row| row.stage_calls.len())
            .sum::<usize>()
            + module
                .generated_let_bindings
                .iter()
                .map(|row| row.uses.len())
                .sum::<usize>()
    } else {
        0
    };
    // Capture and requery are distinct simultaneous record buffers.
    let checking = resident + checker_arrays.into_iter().sum::<usize>() + checker + seeds + seeds;
    // The producer's five arrays and total coexist with the independent
    // checker's six arrays and total, and one requested seed buffer.
    let reverse = resident + if structural { 11 * d + 2 } else { 0 } + seeds;
    (walk.max(checking).max(reverse), walk, checking, reverse)
}

fn p1_control(acquired: &Acquired<'_>) {
    let (expected, _, _, _) = expected_peak(acquired);
    let (observer, trace) = observed(None);
    let mut operands = Vec::new();
    let out = acquire(acquired, &observer, &mut |operand| {
        operands.push(operand);
        assert_eq!(
            trace.borrow().attempted,
            vec![
                (AuthorityWorkV1::Operation, 8),
                (AuthorityWorkV1::Operation, 71),
                (AuthorityWorkV1::Operation, 85),
                (AuthorityWorkV1::Operation, 5)
            ]
        );
        if operand <= expected {
            Ok(())
        } else {
            Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "C3 B12 P1",
                limit: expected,
            })
        }
    })
    .unwrap();
    assert_eq!(operands, vec![expected]);
    assert_eq!(out.retained.ord.len(), acquired.module.definitions.len());
    assert!(
        trace.borrow().attempted.len() > 1,
        "exact authorization reaches later phases"
    );
    let (observer, trace) = observed(None);
    let mut operands = Vec::new();
    let result = acquire(acquired, &observer, &mut |operand| {
        operands.push(operand);
        if operand <= expected - 1 {
            Ok(())
        } else {
            Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "C3 B12 P1",
                limit: expected - 1,
            })
        }
    });
    assert!(
        matches!(result, Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded { resource: "C3 B12 P1", limit })) if limit == expected - 1)
    );
    assert_eq!(operands, vec![expected]);
    let trace = trace.borrow();
    assert_eq!(
        trace.attempted,
        vec![
            (AuthorityWorkV1::Operation, 8),
            (AuthorityWorkV1::Operation, 71),
            (AuthorityWorkV1::Operation, 85),
            (AuthorityWorkV1::Operation, 5)
        ]
    );
    assert_eq!(
        trace.accepted, trace.attempted,
        "paid arithmetic remains; no P2/P3 event occurred"
    );
}

#[test]
fn c4_b12_p1_reverse_peak_exact_and_one_short_from_live_buffers() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (module, _) = occurrence_origin_fixture(0);
    let mode = raw_mode(&module);
    let acquired = selected(
        &module,
        &mode,
        module.callable_topology.as_ref(),
        &hmeta_profile,
    );
    assert!(!acquired.extents.transport.selected);
    let (peak, walk, checking, reverse) = expected_peak(&acquired);
    assert_eq!(walk - checking, module.definitions.len());
    assert_eq!(reverse - walk, 5 * module.definitions.len() + 1);
    assert_eq!(peak, reverse);
    p1_control(&acquired);
}

#[test]
fn c3_b12_p1_checker_seed_peak_exact_and_one_short_from_live_buffers() {
    on_stack(|| {
        let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();
        let module = source_fixture();
        let mode = PrivateI2paSourceModeV1::Production;
        let acquired = selected(
            &module,
            &mode,
            module.callable_topology.as_ref(),
            &hmeta_profile,
        );
        assert!(acquired.extents.transport.selected);
        assert!(
            acquired.extents.transport.application_calls + acquired.extents.transport.binding_uses
                > 0
        );
        let (peak, walk, checking, reverse) = expected_peak(&acquired);
        assert!(checking > walk);
        assert!(
            checking > reverse,
            "transport/requery is this fixture's peak"
        );
        assert_eq!(peak, checking);
        p1_control(&acquired);
    });
}

#[test]
fn c3_b12_raw_occurrences_and_finish_preserve_buffers_without_seed_storage() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    for noise in [0, 7] {
        let (module, owner) = occurrence_origin_fixture(noise);
        assert_eq!(module.definitions.len(), 2);
        let mode = raw_mode(&module);
        let acquired = selected(&module, &mode, None, &hmeta_profile);
        assert!(!acquired.extents.transport.selected);
        assert_eq!(acquired.extents.transport.b12_kinds, [0, 1, 2]);
        let out = acquire(&acquired, &AuthorityObservationV1::disabled(), &mut |_| {
            Ok(())
        })
        .unwrap();
        assert_eq!(out.retained.ord, vec![0, 0]);
        assert_eq!(out.retained.trav[owner.index()], 3);
        assert_eq!(out.retained.trav.iter().sum::<usize>(), 3);
        assert_eq!(out.local[owner.index()], 2);
        assert_eq!(out.helpers, vec![2, 0]);
        assert_eq!(out.retained.current, vec![0, 0]);
        assert_eq!(out.retained.total, 3);
        assert!(out.retained.seeds.is_empty());
        assert_eq!(out.retained.seeds.capacity(), 0);
        let pointers = (
            out.retained.ord.as_ptr(),
            out.retained.trav.as_ptr(),
            out.retained.current.as_ptr(),
        );
        let retained = out
            .finish(
                CheckedWeights {
                    // The owner makes two distinct constructions of helper 0. Neither
                    // helper has another origin source; these are fixture facts.
                    origin_catalogue: vec![0, 2],
                    max_origin_list: vec![0, 2],
                },
                &AuthorityObservationV1::disabled(),
            )
            .unwrap();
        assert_eq!(
            pointers,
            (
                retained.ord.as_ptr(),
                retained.trav.as_ptr(),
                retained.current.as_ptr()
            )
        );
        assert_eq!(retained.current, vec![0, 0]);
    }
}

#[test]
fn c3_b12_raw_empty_and_unreachable_kind_choose_distinct_storage_routes() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (mut module, ordinals) = super::super::super::tests::acyclic_direct_chain_fixture(2);
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let acquired = selected(&module, &mode, None, &hmeta_profile);
    assert_eq!(acquired.extents.transport.b12_kinds, [0; 3]);
    let empty = acquire(&acquired, &AuthorityObservationV1::disabled(), &mut |_| {
        Ok(())
    })
    .unwrap();
    assert!(empty.retained.ord.is_empty());
    assert!(empty.retained.trav.is_empty());
    assert!(empty.retained.current.is_empty());
    assert!(empty.local.is_empty());
    assert!(empty.helpers.is_empty());
    assert_eq!(empty.retained.total, 0);
    assert_eq!(empty.retained.seeds.capacity(), 0);
    drop(acquired);
    // Relevant only in the arena: no owner root or structural edge reaches it.
    module.graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::VectorMap,
            arity: 2,
        },
        SourceAnchor::Synthetic,
    );
    let acquired = selected(&module, &mode, None, &hmeta_profile);
    assert_eq!(acquired.extents.transport.b12_kinds, [0, 1, 0]);
    let unreachable = acquire(&acquired, &AuthorityObservationV1::disabled(), &mut |_| {
        Ok(())
    })
    .unwrap();
    assert_eq!(unreachable.retained.ord, vec![0, 0]);
    assert_eq!(unreachable.retained.trav, vec![0, 0]);
    assert_eq!(unreachable.retained.current, vec![0, 0]);
    assert_eq!(unreachable.local, vec![0, 0]);
    assert_eq!(unreachable.helpers, vec![0, 0]);
    assert_eq!(unreachable.retained.total, 0);
    assert_eq!(unreachable.retained.seeds.capacity(), 0);
}

fn tuples() -> Vec<TransportSeedV1> {
    (0..3)
        .map(|i| TransportSeedV1 {
            dest_owner: DefId::new(5),
            key: MonoCatId::new(10 + i),
            key_kind: if i == 2 {
                TransportSeedKind::Use
            } else {
                TransportSeedKind::Result
            },
            origin_owner: DefId::new(20 + i),
            origin_node: MonoCatId::new(30 + i),
            helper: DefId::new(if i == 1 { 2 } else { 1 }),
            protocol: CallableEntrySignatureId::new(40 + i),
            entry: DefId::new(50 + i),
            stage: i,
        })
        .collect()
}

fn buffers(captured: Vec<TransportSeedV1>, requeried: Vec<TransportSeedV1>) -> SeedBuffers {
    SeedBuffers {
        bound: captured.len().max(requeried.len()),
        captured,
        requeried,
    }
}

#[test]
fn c3_b12_p4_complete_nine_field_mismatch_and_key_association_controls() {
    let expected = tuples();
    for field in 0..9 {
        let mut captured = expected.clone();
        let seed = &mut captured[0];
        match field {
            0 => seed.dest_owner = DefId::new(6),
            1 => seed.key = MonoCatId::new(9),
            2 => seed.key_kind = TransportSeedKind::Use,
            3 => seed.origin_owner = DefId::new(19),
            4 => seed.origin_node = MonoCatId::new(29),
            5 => seed.helper = DefId::new(3),
            6 => seed.protocol = CallableEntrySignatureId::new(39),
            7 => seed.entry = DefId::new(49),
            8 => seed.stage += 1,
            _ => unreachable!(),
        }
        assert_eq!(
            finalize_seeds(
                buffers(captured, expected.clone()),
                expected.len(),
                &AuthorityObservationV1::disabled()
            ),
            Err(Error::SeedRequeryMismatch),
            "field {field}"
        );
    }
    for requery_side in [false, true] {
        for duplicate in [false, true] {
            let mut changed = expected.clone();
            if duplicate {
                changed.push(changed[0]);
            } else {
                changed.pop();
            }
            let (captured, requeried) = if requery_side {
                (expected.clone(), changed)
            } else {
                (changed, expected.clone())
            };
            let (observer, trace) = observed(None);
            assert_eq!(
                finalize_seeds(buffers(captured, requeried), expected.len(), &observer),
                Err(Error::SeedRequeryMismatch)
            );
            assert_eq!(
                trace.borrow().attempted,
                vec![(AuthorityWorkV1::Operation, 4)],
                "length refusal precedes sort and tuple access"
            );
        }
    }
    let mut duplicated_key = expected.clone();
    duplicated_key[1] = duplicated_key[0];
    assert_eq!(
        finalize_seeds(
            buffers(duplicated_key, expected.clone()),
            expected.len(),
            &AuthorityObservationV1::disabled()
        ),
        Err(Error::SeedRequeryMismatch)
    );
    let mut swapped = expected.clone();
    // Keep destination, key and kind; swap all six residual-origin fields.
    let a = expected[0];
    let b = expected[1];
    swapped[0] = TransportSeedV1 {
        dest_owner: a.dest_owner,
        key: a.key,
        key_kind: a.key_kind,
        ..b
    };
    swapped[1] = TransportSeedV1 {
        dest_owner: b.dest_owner,
        key: b.key,
        key_kind: b.key_kind,
        ..a
    };
    assert_eq!(
        finalize_seeds(
            buffers(swapped, expected.clone()),
            expected.len(),
            &AuthorityObservationV1::disabled()
        ),
        Err(Error::SeedRequeryMismatch)
    );
}

#[test]
fn c3_b12_p4_ordering_and_tuple_work_exact_and_one_short_keep_prior_debits() {
    let expected = tuples();
    let n = expected.len();
    // Two in-place sort operands, one for each distinct ordering; equality has
    // nine fields plus one loop step. Four operations price length checking.
    let ordering = n + n;
    let operation = 4 + (9 + 1) * n;
    let mut captured = expected.clone();
    captured.reverse();
    let expected_order = vec![expected[0], expected[2], expected[1]];
    let complete = vec![
        (AuthorityWorkV1::Operation, 4),
        (AuthorityWorkV1::Ordering, n),
        (AuthorityWorkV1::Operation, 10),
        (AuthorityWorkV1::Operation, 10),
        (AuthorityWorkV1::Operation, 10),
        (AuthorityWorkV1::Ordering, n),
    ];
    for (work, exact) in [
        (AuthorityWorkV1::Ordering, ordering),
        (AuthorityWorkV1::Operation, operation),
    ] {
        let (observer, trace) = observed(Some((work, exact)));
        assert_eq!(
            finalize_seeds(buffers(captured.clone(), expected.clone()), n, &observer).unwrap(),
            expected_order
        );
        assert_eq!(trace.borrow().attempted, complete);
        assert_eq!(trace.borrow().accepted, complete);
        let (observer, trace) = observed(Some((work, exact - 1)));
        assert!(
            matches!(finalize_seeds(buffers(captured.clone(), expected.clone()), n, &observer), Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded { resource: BUDGET_RESOURCE, limit })) if limit == exact - 1)
        );
        let target = if work == AuthorityWorkV1::Ordering {
            complete.len()
        } else {
            complete.len() - 1
        };
        assert_eq!(trace.borrow().attempted, complete[..target]);
        assert_eq!(trace.borrow().accepted, complete[..target - 1]);
    }
    // A one-short first-sort operand denies before every tuple comparison.
    let (observer, trace) = observed(Some((AuthorityWorkV1::Ordering, n - 1)));
    assert!(matches!(
        finalize_seeds(buffers(captured, expected), n, &observer),
        Err(Error::Observed(_))
    ));
    assert_eq!(trace.borrow().attempted, complete[..2]);
    assert_eq!(trace.borrow().accepted, complete[..1]);
}

#[test]
fn c4_b12_zero_definition_kind_present_keeps_reverse_headers() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let mut module = MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new());
    module
        .graph
        .add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
    module.callable_topology = Some(build_topology(&module).unwrap());
    let mode = raw_mode(&module);
    let acquired = selected(&module, &mode, None, &hmeta_profile);
    assert!(module.definitions.is_empty());
    assert_ne!(acquired.extents.transport.b12_kinds, [0; 3]);
    assert!(!acquired.extents.transport.selected);
    let (peak, walk, checking, reverse) = expected_peak(&acquired);
    // d=0 does not erase the kind-present selection. The producer's total and
    // the checker's total coexist even with no dense-array payload or seed.
    assert_eq!(walk, checking);
    assert_eq!(reverse, walk + 1);
    assert_eq!(peak, reverse);
    p1_control(&acquired);
}

// C4 Slice 3 (C4-S3-PATCH-01), NOT RUN at delivery: L4 moves the six checked
// walk scalars and W_cc out of the census at finish. Operand sources: R-W2's
// PAPER_OPERANDS "W2" (35, 140, 7, 0, 0, 0; no CurrentClosure) and the RC
// fixture's hand count (helper: 5 occurrences, path elements 6, depth 2, one
// CurrentClosure; owner: one Fix naming the helper, so W_cc = 1). The debit
// order is the R1 account's: Operation 3, d for the W_cc sum, d for the mask,
// then 7 for the move.
fn c4s3_finish_subjects() -> Vec<(MonoCatModule, [usize; 7], Vec<usize>, Vec<u64>)> {
    let (rw2, _) = occurrence_origin_fixture(0);
    let (rc, _, helper) =
        crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::recursive_current_origin_fixture();
    assert_eq!(helper, DefId::new(0));
    vec![
        (rw2, [35, 140, 7, 0, 0, 0, 0], vec![0, 0], vec![0, 2]),
        (rc, [6, 6, 2, 0, 0, 1, 1], vec![1, 0], vec![1, 1]),
    ]
}

fn c4s3_totals(values: [usize; 7]) -> ScanTotals {
    ScanTotals {
        occurrences: values[0],
        path_elements: values[1],
        maximum_depth: values[2],
        direct_calls: values[3],
        iterations: values[4],
        current_closures: values[5],
        current_closure_work: values[6],
    }
}

#[test]
fn c4s3_finish_with_totals_moves_checked_scalars_and_w_cc_before_masking() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    for (module, values, bits, weights) in c4s3_finish_subjects() {
        let mode = raw_mode(&module);
        let acquired = selected(&module, &mode, None, &hmeta_profile);
        let out = acquire(&acquired, &AuthorityObservationV1::disabled(), &mut |_| {
            Ok(())
        })
        .unwrap();
        let (observer, trace) = observed(None);
        let (retained, totals) = out
            .finish_with_totals(
                CheckedWeights {
                    origin_catalogue: weights.clone(),
                    max_origin_list: weights.clone(),
                },
                &observer,
            )
            .unwrap();
        assert_eq!(totals, c4s3_totals(values));
        assert_eq!(retained.current, bits);
        let d = module.definitions.len();
        let operation = AuthorityWorkV1::Operation;
        assert_eq!(
            trace.borrow().accepted,
            vec![
                (operation, 3),
                (operation, d),
                (operation, d),
                (operation, 7)
            ]
        );
    }
}

#[test]
fn c4s3_x17_finish_w_cc_sum_and_move_exact_and_one_short() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    for (module, _, _, weights) in c4s3_finish_subjects() {
        let d = module.definitions.len();
        let operation = AuthorityWorkV1::Operation;
        // The W_cc sum debit (cumulative 3 + d) and the move (3 + 2d + 7).
        for (exact, accepted) in [(3 + d, 1usize), (3 + 2 * d + 7, 3)] {
            for short in [false, true] {
                let mode = raw_mode(&module);
                let acquired = selected(&module, &mode, None, &hmeta_profile);
                let out = acquire(&acquired, &AuthorityObservationV1::disabled(), &mut |_| {
                    Ok(())
                })
                .unwrap();
                let limit = if short { exact - 1 } else { exact };
                let (observer, trace) = observed(Some((operation, limit)));
                let result = out.finish_with_totals(
                    CheckedWeights {
                        origin_catalogue: weights.clone(),
                        max_origin_list: weights.clone(),
                    },
                    &observer,
                );
                let trace = trace.borrow();
                if short {
                    assert!(result.is_err(), "one short refuses before its effect");
                    assert_eq!(trace.accepted.len(), accepted);
                    assert_eq!(trace.attempted.len(), accepted + 1);
                } else if accepted == 3 {
                    assert!(result.is_ok());
                    assert_eq!(trace.accepted.len(), 4);
                } else {
                    // The sum passes exactly; the next debit is the first over.
                    assert!(result.is_err());
                    assert_eq!(trace.accepted.len(), accepted + 1);
                }
            }
        }
    }
}
