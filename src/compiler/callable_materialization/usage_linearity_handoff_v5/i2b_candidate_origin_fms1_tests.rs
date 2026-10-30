//! FM-S-1 raw computed-callee control. This does not establish textual support.
//! The raw builder adapts one acquired owner; it never republishes a typestate.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::SemanticMorphismSignature;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

const RAW_BUILDER: &str = "fms1_raw_computed_callee_v1";
const SEED_TEXT: &str = concat!(
    "fn{main, {}, let{q, adder{10}, q{2}}}\n",
    "fn{adder, {a, b}, add{a, b}}\n",
);
const CHAINED_HEAD_TEXT: &str = concat!(
    "fn{main, {}, if{eq{0, 0}, adder{10}, adder{11}}{2}}\n",
    "fn{adder, {a, b}, add{a, b}}\n",
);

fn emit(row: serde_json::Value) {
    println!("FMS1_JSON {}", serde_json::to_string(&row).unwrap());
}

fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("fms1-owning-control".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("FMS1 owning worker")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquire(text: &str, case: &str) -> Result<SemanticallyTypedMonoCatProgram, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory =
        std::env::temp_dir().join(format!("loom_fms1_{}_{}", std::process::id(), serial,));
    std::fs::create_dir(&directory).expect("FMS1 owns a fresh directory");
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Fms1".into()],
        Vec::new(),
    )
    .unwrap();
    let failed = |stage: &str, error: String| {
        emit(json!({"case": case, "mode": "textual", "stage": stage,
            "source_text": text, "acquisition": serial, "acquisitions": 1,
            "disposition": "failed_source", "error": error,
            "transported_fms1": "NOT_ESTABLISHED"}));
        format!("{stage}: {error}")
    };
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .map_err(|error| failed("Source.link", format!("{error:#}")))?;
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    assert_eq!(
        parsed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(parsed.module())
        .map_err(|error| failed("Source.authority", format!("{error:?}")))?;
    let erased = EvidenceErasedMonoCatProgram::validate(parsed)
        .map_err(|error| failed("Source.evidence-erasure", format!("{error:?}")))?;
    let typed = semantic_signature::derive(erased)
        .map_err(|error| failed("Source.semantic-derive", format!("{error:#}")))?;
    independently_validate_module_source_authority(typed.module())
        .map_err(|error| failed("Typed.authority", format!("{error:?}")))?;
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    assert!(typed.module().callable_topology.is_none());
    emit(json!({"case": case, "mode": "textual", "stage": "Typed",
        "source_text": text, "acquisition": serial, "acquisitions": 1,
        "disposition": "acquired", "transported_fms1": "NOT_ESTABLISHED"}));
    Ok(typed)
}

struct RawFixture {
    module: MonoCatModule,
    owner: DefId,
    invocation: MonoCatId,
    select: MonoCatId,
    known: MonoCatId,
    other: MonoCatId,
    residual: crate::compiler::source_entry_transport::ResidualConstruction,
}

fn raw_fixture(typed: &SemanticallyTypedMonoCatProgram, mixed: bool) -> RawFixture {
    let original = typed.module();
    let baseline = crate::compiler::source_entry_transport::reconstruct_local(original)
        .expect("unmodified acquired source must pass SET");
    assert_eq!(original.generated_let_bindings.len(), 1);
    let binding = &original.generated_let_bindings[0];
    let [known] = binding.uses.as_ref() else {
        panic!("one actual seed binding read")
    };
    let known = *known;
    assert!(matches!(original.graph.nodes[known], MonoCatNode::CatSnd));
    let residual = baseline.uses[&known];
    assert_eq!(baseline.results.get(&binding.value), Some(&residual));
    let MonoCatNode::CatCurry { func: owner, .. } = original.graph.nodes[binding.construction]
    else {
        panic!("actual generated Let helper")
    };
    let selected: Vec<_> = original
        .source_applications
        .iter()
        .filter(|row| row.reference == known)
        .collect();
    let [removed] = selected.as_slice() else {
        panic!("one seed selected application row")
    };
    let [invocation] = removed.stage_calls.as_ref() else {
        panic!("one seed invocation")
    };
    let invocation = *invocation;
    assert_eq!(original.definitions[owner].root, invocation);
    let MonoCatNode::CatEval {
        closure,
        ref arguments,
    } = original.graph.nodes[invocation]
    else {
        panic!("seed helper root is the actual invocation")
    };
    assert_eq!(closure, known);
    assert_eq!(arguments.len(), 1);

    // Explicit raw-fixture adaptation: the computed callee is not represented by
    // the original selected q application row. Remove exactly that row, retain
    // all other rows, and report it. This is not a source-authority repair.
    let mut module = original.clone();
    module
        .source_applications
        .retain(|row| row.reference != known);
    assert_eq!(
        module.source_applications.len() + 1,
        original.source_applications.len()
    );
    let semantic = module
        .callable_signatures
        .semantic(module.callable_signatures.by_definition[owner].unwrap())
        .unwrap();
    let source = original
        .projection_bodies
        .body(original, owner)
        .unwrap()
        .map(|body| body.input())
        .or_else(|| {
            original
                .node_semantic_signatures
                .get(invocation)
                .and_then(Option::as_ref)
                .map(|signature| signature.source)
        })
        .unwrap_or(semantic.domain);
    let target = semantic.codomain;
    let callable = module
        .callable_signatures
        .objects
        .iter()
        .find_map(|(id, object)| {
            matches!(object,
            crate::pcg::callable_signature::SemanticObject::Callable(p) if *p == residual.protocol
        ).then_some(id)
        })
        .expect("actual residual callable semantic object");
    let other = module.graph.add_node(
        if mixed {
            MonoCatNode::CatConstant("fms1.raw.opaque.callable".into())
        } else {
            MonoCatNode::CatSnd
        },
        SourceAnchor::Synthetic,
    );
    if !mixed {
        module.generated_let_bindings[0].uses = vec![known, other].into_boxed_slice();
    }
    let condition = module
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let select = module.graph.add_node(
        MonoCatNode::CatSelect {
            cond: condition,
            then_branch: known,
            else_branch: other,
        },
        SourceAnchor::Synthetic,
    );
    let MonoCatNode::CatEval { closure, .. } = &mut module.graph.nodes[invocation] else {
        unreachable!()
    };
    *closure = select;
    // Raw annotations expose the same exact semantic protocol to both leaves.
    // No candidate population, construction origin, quota or typestate is forged.
    module.node_semantic_signatures[invocation] =
        Some(SemanticMorphismSignature { source, target });
    for node in [known, other, select] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source,
            target: callable,
        });
    }
    module.callable_topology = None;
    module.callable_topology =
        Some(build_topology(&module).expect("fresh raw computed-callee topology"));
    emit(
        json!({"case": if mixed { "mixed" } else { "known_only" }, "mode": "raw_fixture",
        "raw_builder": RAW_BUILDER, "seed_source_text": SEED_TEXT,
        "fixture_adaptation": {"removed_application_source": format!("{:?}", removed.source),
            "removed_reference": format!("{:?}", known),
            "removed_stage_calls": format!("{:?}", removed.stage_calls),
            "added_selected_use": !mixed},
        "source_support": "NOT_ESTABLISHED", "typestate_publication": "NONE"}),
    );
    RawFixture {
        module,
        owner,
        invocation,
        select,
        known,
        other,
        residual,
    }
}

fn run_raw(mixed: bool) {
    let case = if mixed { "mixed" } else { "known_only" };
    let typed =
        acquire(SEED_TEXT, case).unwrap_or_else(|error| panic!("seed acquisition: {error}"));
    let original = typed.module().clone();
    let fixture = raw_fixture(&typed, mixed);
    let RawFixture {
        module,
        owner,
        invocation,
        select,
        known,
        other,
        residual,
    } = &fixture;
    let topology = module.callable_topology.as_ref().unwrap();
    let before = topology.canonical_bytes().to_vec();
    let checked = crate::compiler::source_entry_transport::reconstruct_local(module).unwrap();
    assert_eq!(checked.uses.get(known), Some(residual));
    assert_eq!(checked.uses.contains_key(other), !mixed);
    if !mixed {
        assert_eq!(checked.uses.get(other), Some(residual));
    }
    assert!(!checked.results.contains_key(select));
    assert!(!checked.uses.contains_key(select));
    assert!(!checked.calls.contains_key(invocation));
    assert_eq!(module.definitions[*owner].root, *invocation);
    assert!(
        matches!(&module.graph.nodes[*invocation], MonoCatNode::CatEval { closure, .. } if closure == select)
    );
    assert!(
        matches!(&module.graph.nodes[*select], MonoCatNode::CatSelect {
        then_branch, else_branch, .. } if then_branch == known && else_branch == other)
    );
    let paths = topology.structural_occurrences();
    assert_eq!(
        paths.at(*owner, *invocation).unwrap()[0].as_ref(),
        &[] as &[u16]
    );
    assert_eq!(paths.at(*owner, *known).unwrap()[0].as_ref(), &[0, 1]);
    assert_eq!(paths.at(*owner, *other).unwrap()[0].as_ref(), &[0, 2]);
    assert_eq!(paths.at(*owner, *known).unwrap().len(), 1);
    assert_eq!(paths.at(*owner, *other).unwrap().len(), 1);
    assert!(topology.construction_at(*owner, *known).is_none());
    assert!(topology.construction_at(*owner, *other).is_none());

    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        sink.borrow_mut().push((kind, amount));
        Ok(())
    });
    let ordinals = module
        .definitions
        .iter()
        .filter(|(_, data)| data.kind != DefinitionKind::Closure)
        .enumerate()
        .map(|(i, (definition, _))| (definition, u32::try_from(i + 1).unwrap()))
        .collect();
    let sources =
        SourceOwnerAuthoritySetV1::fixture_observed(module, &ordinals, &observer).unwrap();
    let shadow = derive_shadow_with_order_selected_observed(
        module,
        &sources,
        I1Limits::default(),
        TraversalOrder::Forward,
        EntryDerivationModeV1::EntryV1,
        &observer,
    )
    .unwrap();
    independently_reconstruct_selected_observed(
        module,
        &sources,
        &shadow,
        EntryDerivationModeV1::EntryV1,
        &observer,
    )
    .unwrap();
    let mut session = I1Session::observed(I1Limits::default(), &observer);
    let mut budget = I2bOriginBudget::new(I2bOriginLimits::default());
    assert!(
        construction_origins_observed(
            topology,
            &shadow,
            *owner,
            *known,
            &[0, 1],
            &mut session,
            &mut budget,
            &observer
        )
        .unwrap()
        .is_none()
    );
    let expected =
        transport_origin_observed(&shadow, *residual, &mut session, &mut budget, &observer)
            .unwrap();
    let OriginFlowTree::Callable {
        protocol,
        knowledge: OriginKnowledgeState::Closed(expected),
    } = expected
    else {
        panic!("checked transport must yield a known singleton")
    };
    assert_eq!(protocol, residual.protocol);
    if mixed {
        assert!(
            matches!(open_target_shape(module, *other).unwrap(), OriginFlowTree::Callable {
            protocol, knowledge: OriginKnowledgeState::Open(_) } if protocol == residual.protocol)
        );
    }
    let replay = derive_native_ordinary_origin_replay_with_order_observed(
        module,
        &shadow,
        I2bOriginLimits::default(),
        TraversalOrder::Forward,
        &observer,
    )
    .unwrap();
    let population: BTreeSet<_> = topology
        .call_sites()
        .iter()
        .filter(|(_, call)| matches!(call.edge, CallableEdge::Indirect { .. }))
        .flat_map(|(_, call)| {
            topology
                .structural_occurrences()
                .at(call.owner_definition, call.node)
                .unwrap()
                .iter()
                .map(move |path| (call.owner_definition, path.to_vec()))
        })
        .collect();
    let actual_population: BTreeSet<_> = replay
        .invocations
        .iter()
        .map(|value| (value.owner_definition, value.structural_occurrence.to_vec()))
        .collect();
    assert_eq!(replay.invocations.len(), population.len());
    assert_eq!(
        actual_population, population,
        "complete invocation population, not the chosen use alone"
    );
    let chosen: Vec<_> = replay
        .invocations
        .iter()
        .filter(|value| value.owner_definition == *owner && value.structural_occurrence.is_empty())
        .collect();
    let [chosen] = chosen.as_slice() else {
        panic!("exact chosen computed-callee invocation")
    };
    assert_eq!(chosen.local_protocol, residual.protocol);
    if mixed {
        assert_eq!(chosen.candidates, OriginAwareCandidateKnowledgeV1::Open);
        assert_eq!(
            chosen.protocol_use_declaration,
            OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
        );
        assert!(
            chosen.candidate_origin_declarations.is_empty(),
            "no closed-subset C8 declaration inputs"
        );
    } else {
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &chosen.candidates else {
            panic!("positive transported twin must be closed")
        };
        let [arm] = arms.as_ref() else {
            panic!("one residual helper")
        };
        assert_eq!(arm.definition, residual.helper);
        assert_eq!(
            arm.origins.iter().cloned().collect::<BTreeSet<_>>(),
            expected[&residual.helper]
        );
        assert_eq!(
            arm.origins.len(),
            1,
            "two transport reads retain one exact residual origin"
        );
        assert_eq!(
            chosen.protocol_use_declaration,
            OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
        );
        assert_eq!(chosen.candidate_origin_declarations.len(), 1);
    }
    independently_reconstruct_native_ordinary_origin_replay_observed(
        module, &shadow, &replay, &observer,
    )
    .unwrap();
    assert!(
        events
            .borrow()
            .iter()
            .any(|(kind, amount)| *kind == AuthorityWorkV1::RecordVisit && *amount > 0)
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|(kind, amount)| *kind == AuthorityWorkV1::RecordReservation && *amount > 0)
    );
    assert!(
        events
            .borrow()
            .iter()
            .any(|(kind, amount)| *kind == AuthorityWorkV1::CanonicalByteWrite && *amount > 0)
    );
    let denied = AuthorityObservationV1::new(|_, _| {
        Err(AuthorityObservationFailureV1::Limit {
            resource: "FMS1 owner denial",
            limit: 0,
        })
    });
    assert!(matches!(
        derive_native_ordinary_origin_replay_with_order_observed(
            module,
            &shadow,
            I2bOriginLimits::default(),
            TraversalOrder::Forward,
            &denied
        ),
        Err(I2bOriginError::Identity(I1Error::ObservationInterrupted))
    ));
    assert!(denied.failure().is_some());
    assert_eq!(topology.canonical_bytes(), before.as_slice());
    assert!(
        typed
            .module()
            .graph
            .nodes
            .iter()
            .eq(original.graph.nodes.iter())
    );
    assert_eq!(
        typed.module().source_applications,
        original.source_applications
    );
    assert_eq!(
        typed.module().generated_let_bindings,
        original.generated_let_bindings
    );
    independently_validate_module_source_authority(typed.module()).unwrap();
    emit(
        json!({"case": case, "mode": "raw_fixture", "raw_builder": RAW_BUILDER,
        "source_text": SEED_TEXT, "transport": {"kind": "uses", "key": format!("{known:?}"),
            "residual_owner": format!("{:?}", residual.owner), "residual_node": format!("{:?}", residual.node),
            "helper": format!("{:?}", residual.helper), "entry": format!("{:?}", residual.entry), "stage": residual.stage},
        "chosen": {"owner": format!("{owner:?}"), "node": format!("{invocation:?}"), "occurrence": [],
            "select": format!("{select:?}"), "known_path": [0, 1], "other_path": [0, 2]},
        "expected": if mixed { "Open" } else { "Closed_exact_transport_origin" },
        "actual": if mixed { "Open" } else { "Closed_exact_transport_origin" },
        "recorded_population": replay.invocations.len(), "complete_population": population.len(),
        "candidate_declarations": chosen.candidate_origin_declarations.len(),
        "observer_events": events.borrow().len(), "custody": "intact", "independent_reconstruction": "passed",
        "source_support": "NOT_ESTABLISHED", "c8_execution": "NOT_RUN",
        "closed_subset_c8_inputs": if mixed { "absent" } else { "known_only" }}),
    );
}

#[test]
fn fms1_textual_chained_head_records_admission_boundary() {
    on_stack(|| {
        let result = acquire(CHAINED_HEAD_TEXT, "chained_head_candidate");
        if result.is_ok() {
            emit(json!({"case": "chained_head_candidate", "mode": "textual",
                "disposition": "unexpectedly_reached_Typed", "source_text": CHAINED_HEAD_TEXT,
                "transported_fms1": "NOT_ESTABLISHED", "required_followup": "source_bound_replacement_control"}));
        }
        assert!(
            result.is_err(),
            "a newly admitted chained head needs a source-bound replacement control"
        );
    });
}

#[test]
fn fms1_raw_known_only_twin_has_exact_transported_origin() {
    on_stack(|| run_raw(false));
}

#[test]
fn fms1_raw_transported_known_and_open_same_callee_records_open() {
    on_stack(|| run_raw(true));
}

/// C4 reuses the existing raw builder; this does not admit textual computed heads.
pub(in crate::compiler::callable_materialization::usage_linearity_handoff_v5) fn c4_raw_fixture(
    mixed: bool,
) -> (MonoCatModule, DefId, DefId) {
    let typed = acquire(SEED_TEXT, "c4-raw-transport").unwrap();
    let raw = raw_fixture(&typed, mixed);
    (raw.module, raw.owner, raw.residual.helper)
}
