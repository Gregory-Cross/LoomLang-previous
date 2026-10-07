//! S4-PROBE-01 (C4 Slice 4 entry, Codex A's piece card): actual layouts and
//! declaration-bound inventories of the existing CM flow trees and selected
//! local frames (an M-1 subset) and the current ordinary-route observations
//! (an E4-5 baseline). R2 answers Codex B's B-S4P-1..3 and Codex C's
//! C-S4P-1..4 and I-S4P-1. Every control here is NOT RUN at proposal delivery.
//!
//! A pass establishes only what the named checks check: the bounded test
//! collector's run/use accounting reconciles with each completed replay, one
//! raw subject (OOI) matches facts derived from its fixture literal, begun
//! steps that refuse are never reported as skipped, and the selected requests
//! give equal typed projections with and without collection. It is no
//! semantic positive, E4-5 completion, equivalence or Blocker result. The
//! S4-FLOW' provider, the M20 trace and guard and C12 do not exist: NOT RUN.

use super::*;
use crate::compiler::callable_materialization as cm;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{
    AuthorityObservationFailureV1, AuthorityWorkV1,
};
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use crate::structure_graph::StructureGraph;
use cm::s4_probe::{
    self as probe, FrameSite, Knowledge, RunResult, Snapshot, Step, UseOutcome, UseStage,
};
use cranelift_entity::EntityRef;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::mem::{align_of, size_of};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

/// W1, byte for byte as c3_weighting_textual_tests.rs:17 (c1b1e92).
const W1_TEXT: &str = "fn{main, {}, let{q, recur{10}, add{q{2}, q{3}}}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
/// MA, byte for byte as i2p_source_eligibility.rs:51-54.
const MA_PATH: &str = "tests/fixtures/lir/make_adder.loom";
const MA_TEXT: &str = "fn{main, {x, y}, apply{make_adder{x}, y}}\nfn{apply, {f, arg}, f{arg}}\nfn{make_adder, {x}, fn{inner, {y}, add{x, y}}}\n";

/// Successor kinds named by the piece card and the selection record. None
/// exists with exact selected fields, so none is measured here.
const SUCCESSORS: [&str; 14] = [
    "context",
    "association",
    "family",
    "root",
    "row",
    "blocker",
    "token",
    "metadata",
    "helper",
    "capture",
    "arena",
    "history",
    "evidence",
    "seed",
];

fn on_large_stack(name: &'static str, body: fn()) {
    std::thread::Builder::new()
        .name(name.into())
        .stack_size(64 * 1024 * 1024)
        .spawn(body)
        .unwrap()
        .join()
        .unwrap();
}

// ---------------------------------------------------------------------------
// Acquisition: the existing textual recipe, a fixed corpus file, a temporary
// file for a constant text
// ---------------------------------------------------------------------------

/// The recipe of c3_weighting_textual_tests.rs:42-58 and
/// i2p_source_eligibility.rs:82-91, 228-255: the LoomRegression/Main
/// context, link, evidence erasure, semantic derivation and source authority.
fn acquire_path(path: &std::path::Path) -> SemanticallyTypedMonoCatProgram {
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
        .unwrap();
    let erased = EvidenceErasedMonoCatProgram::validate(parsed).unwrap();
    let typed = semantic_signature::derive(erased).unwrap();
    independently_validate_module_source_authority(typed.module()).unwrap();
    assert!(typed.module().callable_topology.is_none());
    typed
}

/// A fixed corpus file whose bytes must equal the pinned text.
fn acquire_fixture(relative: &str, text: &str) -> SemanticallyTypedMonoCatProgram {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        text.as_bytes(),
        "{relative}: pinned bytes"
    );
    acquire_path(&path)
}

/// A constant text in a fresh temporary file, as c3_weighting_textual_tests.rs:25-41.
fn acquire_temporary(text: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "loom_c4s4_probe_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, AtomicOrdering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    let path = dir.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    let typed = acquire_path(&path);
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    typed
}

/// The existing pub(super) accessor for the fixed I3-A positives
/// (i2p_source_eligibility.rs:273-284).
fn source_eligibility_positive(name: &str) -> SemanticallyTypedMonoCatProgram {
    super::super::super::super::source_eligibility::typed_positive_for_i3a(name)
}

// ---------------------------------------------------------------------------
// Collection checks
// ---------------------------------------------------------------------------

/// Whether a request must reach the native ordinary replay: a Prepared
/// owning result or a successful native route did; a typed refusal may stop
/// earlier, which leaves the replay lawfully NOT REACHED.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    Required,
    Optional,
}

/// The step a begun stage marks `Attempted`, if any.
fn attempted_step(entry: &probe::OrdinaryUse) -> Option<bool> {
    match entry.stage {
        UseStage::TransportProbe => Some(entry.transport == Step::Attempted),
        UseStage::Construction => Some(entry.construction == Step::Attempted),
        UseStage::NodeProtocol => Some(entry.node_signature == Step::Attempted),
        _ => None,
    }
}

fn has_attempted(entry: &probe::OrdinaryUse) -> bool {
    entry.transport == Step::Attempted
        || entry.construction == Step::Attempted
        || entry.node_signature == Step::Attempted
}

/// Collection checks. Returns whether any payload is partial (a truncated
/// owner list or refusal text, I-S4P-1).
///
/// - No overflow, orphan step or busy seam.
/// - Every run either exited after its admitted entry debit, or stayed
///   `Entered` without it (refused at the entry debit, C-S4P-3) and holds no
///   use.
/// - A completed run: every use finished; the distinct (owner, path) keys of
///   its recorded uses number exactly its invocations (B-S4P-2).
/// - A refused run: at most one unfinished use, its last; that use's begun
///   step, if it has one, is `Attempted` (C-S4P-2).
/// - A finished use returned its declared protocol and has no `Attempted`
///   step; a recorded use is `Done`.
/// - `Reach::Required`: at least one run and every run completed (an empty
///   snapshot fails, B-S4P-2).
fn assert_complete(label: &str, snapshot: &Snapshot, reach: Reach) -> bool {
    assert!(snapshot.enabled, "{label}: collected while enabled");
    assert_eq!(
        snapshot.overflow,
        probe::Overflow::default(),
        "{label}: no overflow, orphan step or busy seam"
    );
    let uses: Vec<_> = snapshot.uses.iter().flatten().collect();
    let mut partial = false;
    let mut runs = 0;
    for (index, run) in snapshot.runs.iter().enumerate() {
        let Some(run) = run else { continue };
        runs += 1;
        let mine: Vec<_> = uses
            .iter()
            .filter(|entry| entry.run == Some(index))
            .collect();
        match &run.result {
            RunResult::Entered => {
                assert!(
                    !run.entry_charged && mine.is_empty(),
                    "{label}: run {index} either exited or refused at its entry debit"
                );
                assert!(reach == Reach::Optional, "{label}: run {index} completes");
            }
            RunResult::Completed { invocations } => {
                assert!(run.entry_charged, "{label}: run {index} entry debit");
                assert!(
                    mine.iter()
                        .all(|entry| entry.outcome != UseOutcome::Entered),
                    "{label}: completed run {index} finished every use"
                );
                let recorded: BTreeSet<_> = mine
                    .iter()
                    .filter(|entry| matches!(entry.outcome, UseOutcome::Recorded { .. }))
                    .map(|entry| (entry.owner, entry.path, entry.path_len))
                    .collect();
                assert_eq!(
                    recorded.len(),
                    *invocations,
                    "{label}: run {index} recorded uses reconcile with its invocations"
                );
            }
            RunResult::Refused(text) => {
                partial |= text.truncated;
                assert!(reach == Reach::Optional, "{label}: run {index} completes");
                let unfinished: Vec<_> = mine
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.outcome == UseOutcome::Entered)
                    .collect();
                assert!(
                    unfinished.len() <= 1,
                    "{label}: run {index} one unfinished use"
                );
                if let Some((position, entry)) = unfinished.first() {
                    assert_eq!(*position + 1, mine.len(), "{label}: unfinished use is last");
                    assert_ne!(entry.stage, UseStage::Done, "{label}: unfinished stage");
                    if let Some(attempted) = attempted_step(entry) {
                        assert!(attempted, "{label}: a begun step that refused is Attempted");
                    }
                }
            }
        }
    }
    for (position, entry) in uses.iter().enumerate() {
        assert!(
            entry.run.is_some_and(|run| snapshot.runs[run].is_some()),
            "{label}: use {position} names a recorded run"
        );
        if entry.outcome != UseOutcome::Entered {
            assert!(entry.declared.is_some(), "{label}: use {position} declared");
            assert!(
                !has_attempted(entry),
                "{label}: use {position} no Attempted step"
            );
        }
        if let UseOutcome::Recorded { knowledge, .. } = entry.outcome {
            assert_eq!(entry.stage, UseStage::Done, "{label}: use {position} done");
            if let Knowledge::Closed { truncated, .. } = knowledge {
                partial |= truncated;
            }
        }
    }
    if reach == Reach::Required {
        // Each completed run's uses already reconcile with its invocations; a
        // program without indirect calls lawfully records none.
        assert!(runs > 0, "{label}: the native ordinary replay was reached");
    }
    partial
}

/// After a session ends, the collector is off and empty.
fn assert_off(label: &str) {
    let off = probe::snapshot();
    assert!(!off.enabled, "{label}: collector off");
    assert!(
        off.frames.iter().all(Option::is_none)
            && off.runs.iter().all(Option::is_none)
            && off.uses.iter().all(Option::is_none)
            && off.edges.iter().all(Option::is_none),
        "{label}: nothing collected while off"
    );
    assert_eq!(
        off.overflow,
        probe::Overflow::default(),
        "{label}: off counters"
    );
}

// ---------------------------------------------------------------------------
// M-1: existing CM flow trees and the selected local frames
// ---------------------------------------------------------------------------

/// Exhaustive patterns with typed field bindings: a new variant, field or
/// field type fails compilation, so each line stays the measured inventory.
fn semantic_flow_tree_fields(value: &cm::SemanticFlowTree) -> &'static str {
    match value {
        cm::SemanticFlowTree::Unknown => "Unknown",
        cm::SemanticFlowTree::Object { identity, fields } => {
            let _: (&SemanticObjectId, &Box<[cm::SemanticFlowTree]>) = (identity, fields);
            "Object{identity:SemanticObjectId,fields:Box<[SemanticFlowTree]>}"
        }
        cm::SemanticFlowTree::StructuralProduct(fields) => {
            let _: &Box<[cm::SemanticFlowTree]> = fields;
            "StructuralProduct(Box<[SemanticFlowTree]>)"
        }
    }
}

fn candidate_knowledge_fields(value: &cm::CandidateKnowledgeState) -> &'static str {
    match value {
        cm::CandidateKnowledgeState::NoFlowYet => "NoFlowYet",
        cm::CandidateKnowledgeState::Closed(owners) => {
            let _: &BTreeSet<DefId> = owners;
            "Closed(BTreeSet<DefId>)"
        }
        cm::CandidateKnowledgeState::Open => "Open",
    }
}

fn candidate_flow_tree_fields(value: &cm::CandidateFlowTree) -> &'static str {
    match value {
        cm::CandidateFlowTree::NonCallable => "NonCallable",
        cm::CandidateFlowTree::Callable {
            protocol,
            knowledge,
        } => {
            let _: (&CallableEntrySignatureId, &cm::CandidateKnowledgeState) =
                (protocol, knowledge);
            "Callable{protocol:CallableEntrySignatureId,knowledge:CandidateKnowledgeState}"
        }
        cm::CandidateFlowTree::Product(fields) => {
            let _: &Box<[cm::CandidateFlowTree]> = fields;
            "Product(Box<[CandidateFlowTree]>)"
        }
        cm::CandidateFlowTree::Sum(fields) => {
            let _: &Box<[cm::CandidateFlowTree]> = fields;
            "Sum(Box<[CandidateFlowTree]>)"
        }
    }
}

fn type_reading<T>(name: &str, source: &str, variants: Vec<&'static str>) {
    println!(
        "C4S4_M1_TYPE name={name} source={source} rust_type={} size={} align={} variants=[{}]",
        std::any::type_name::<T>(),
        size_of::<T>(),
        align_of::<T>(),
        variants.join("; ")
    );
}

fn container_reading<T>(role: &str) {
    println!(
        "C4S4_M1_CONTAINER role={role} rust_type={} size={} align={}",
        std::any::type_name::<T>(),
        size_of::<T>(),
        align_of::<T>()
    );
}

/// Existing builders that can reach the selected local frames: the raw
/// h5::tests fixtures of i2p_c4_slice3_tests.rs:237-282 and the W1 and MA
/// textual subjects, each built by CM's V4 builder.
fn m1_drivers() -> Vec<(&'static str, MonoCatModule)> {
    let (rw2, _) = h5::tests::occurrence_origin_fixture(0);
    let (ooi, _) = h5::tests::open_ordinary_indirect_origin_fixture();
    let (rc, _, _) = h5::tests::recursive_current_origin_fixture();
    let (st, _, _) = h5::tests::static_reference_origin_fixture();
    vec![
        ("R-W2", rw2),
        ("OOI", ooi),
        ("RC", rc),
        ("ST", st),
        ("W1", acquire_temporary(W1_TEXT).module().clone()),
        ("MA", acquire_fixture(MA_PATH, MA_TEXT).module().clone()),
    ]
}

fn m1() {
    let semantic = [
        cm::SemanticFlowTree::Unknown,
        cm::SemanticFlowTree::Object {
            identity: SemanticObjectId::new(0),
            fields: Box::new([]),
        },
        cm::SemanticFlowTree::StructuralProduct(Box::new([])),
    ];
    type_reading::<cm::SemanticFlowTree>(
        "SemanticFlowTree",
        "callable_materialization.rs:1639-1647",
        semantic.iter().map(semantic_flow_tree_fields).collect(),
    );
    let knowledge = [
        cm::CandidateKnowledgeState::NoFlowYet,
        cm::CandidateKnowledgeState::Closed(BTreeSet::new()),
        cm::CandidateKnowledgeState::Open,
    ];
    type_reading::<cm::CandidateKnowledgeState>(
        "CandidateKnowledgeState",
        "callable_materialization.rs:1649-1654",
        knowledge.iter().map(candidate_knowledge_fields).collect(),
    );
    let candidate = [
        cm::CandidateFlowTree::NonCallable,
        cm::CandidateFlowTree::Callable {
            protocol: CallableEntrySignatureId::new(0),
            knowledge: cm::CandidateKnowledgeState::Open,
        },
        cm::CandidateFlowTree::Product(Box::new([])),
        cm::CandidateFlowTree::Sum(Box::new([])),
    ];
    type_reading::<cm::CandidateFlowTree>(
        "CandidateFlowTree",
        "callable_materialization.rs:1656-1665",
        candidate.iter().map(candidate_flow_tree_fields).collect(),
    );
    container_reading::<Box<[cm::SemanticFlowTree]>>("SemanticFlowTree children (boxed)");
    container_reading::<Box<[cm::CandidateFlowTree]>>("CandidateFlowTree children (boxed)");
    container_reading::<BTreeSet<DefId>>("CandidateKnowledgeState::Closed set (inline header)");
    container_reading::<Vec<cm::SemanticFlowTree>>("semantic materializer result stack");
    container_reading::<Vec<cm::CandidateFlowTree>>("candidate tree result stacks");
    container_reading::<SemanticObjectId>("SemanticObjectId field");
    container_reading::<CallableEntrySignatureId>("CallableEntrySignatureId field");
    container_reading::<DefId>("DefId set element");
    container_reading::<usize>("frame depth and field counts");
    println!(
        "C4S4_M1_SMALLVEC none: no selected type or frame holds a SmallVec \
         (callable_materialization.rs:1639-1665, 1680-1693, 1847-1851, 1918-1921, 3140-3149)"
    );

    let session = probe::enable();
    for (name, module) in m1_drivers() {
        let built = match cm::build_topology_for_test(&module) {
            Ok(_) => "Ok".to_string(),
            Err(error) => format!("Err({error:?})"),
        };
        println!("C4S4_M1_DRIVER subject={name} v4_build={built}");
    }
    let snapshot = probe::snapshot();
    drop(session);
    assert_off("M-1");
    assert_complete("M-1", &snapshot, Reach::Optional);
    for site in FrameSite::ALL {
        match snapshot.frames[site.slot()] {
            Some(layout) => {
                assert!(!layout.inventory.is_empty(), "{site:?}: bound inventory");
                println!(
                    "C4S4_M1_FRAME site={site:?} identity={} size={} align={} worklist_header={}",
                    layout.identity, layout.size, layout.align, layout.worklist_header
                );
                for (variant, field, ty) in layout.inventory {
                    println!(
                        "C4S4_M1_FRAME_FIELD site={site:?} variant={variant} field={field} type={ty}"
                    );
                }
            }
            None => println!("C4S4_M1_FRAME site={site:?} NOT REACHED"),
        }
    }
    println!(
        "C4S4_M1_FRAME site=JoinCandidateFlows (callable_materialization.rs:2223) NOT SELECTED"
    );
    for kind in SUCCESSORS {
        println!("C4S4_M1_SUCCESSOR kind={kind} UNIMPLEMENTED/NOT MEASURED");
    }
    println!(
        "C4S4_M1_SCOPE existing-tree readings do not close the new-arena M-1 inventory, \
         M-2 or allocator/drop capacity"
    );
}

#[test]
fn c4s4_m1_existing_flow_layouts() {
    on_large_stack("c4s4_m1", m1);
}

// ---------------------------------------------------------------------------
// E4-5: current ordinary-route observations
// ---------------------------------------------------------------------------

/// One owning P preparation as a typed projection (B-S4P-3, C-S4P-4):
/// Prepared gives its returned identities, its derived-index and
/// reconstruction identities, and its readiness record with all 16 P
/// counters; Rejected gives its exact typed stage, error and blocked root.
/// Identities are cloned digests; no authority graph is retained. Also
/// returns whether the returned source holds every semantic authority part
/// of the input, and whether the result is Prepared.
fn project(
    result: PrivateI2paPrepareResultV1,
    before: &MonoCatModule,
    structures: &StructureGraph,
) -> (impl PartialEq + std::fmt::Debug + use<>, bool, bool) {
    match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            let custody = semantic_authority_parts_preserved_for_test(
                before,
                structures,
                prepared.source.module(),
                prepared.source.structures(),
            );
            let projection = Ok((
                prepared.eligible.identity.clone(),
                prepared.exact_witness.identity.clone(),
                prepared.binding.behavior.clone(),
                prepared.binding.identity.clone(),
                prepared.adjuncts.derived_indexes.identity.clone(),
                prepared.adjuncts.reconstruction.identity.clone(),
                prepared.adjuncts.readiness.identity.clone(),
                prepared.adjuncts.readiness.counters,
            ));
            (projection, custody, true)
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            let custody = semantic_authority_parts_preserved_for_test(
                before,
                structures,
                failure.source.module(),
                failure.source.structures(),
            );
            let blocked = failure
                .blocked
                .as_ref()
                .map(|blocked| blocked.identity.clone());
            let projection = Err((failure.stage, failure.error, blocked));
            (projection, custody, false)
        }
    }
}

/// The owning P entrance of i2p_source_eligibility.rs:1309 or, configured,
/// of c3_weighting_textual_tests.rs:275-285. Prints the actual configured
/// profile and limits (B-S4P-N2).
fn prepare_entry(
    id: &str,
    typed: SemanticallyTypedMonoCatProgram,
    configure: fn(&mut PrivateI2paConstructionSessionV1),
) -> (impl PartialEq + std::fmt::Debug + use<>, bool, bool) {
    let before = typed.module().clone();
    let structures = typed.structures().clone();
    let mut session = PrivateI2paConstructionSessionV1::entry(typed);
    configure(&mut session);
    println!(
        "C4S4_E45_CONFIG subject={id} profile={:?} limits={:?}",
        session.derivation_profile, session.limits
    );
    project(session.prepare(), &before, &structures)
}

fn default_entry(_: &mut PrivateI2paConstructionSessionV1) {}

/// c3_weighting_textual_tests.rs:279-284. `SelectedProfile` is `Clone`, not
/// `Copy` (i2p_complete_reservation.rs:173-188), hence the clone here.
fn w1_entry(session: &mut PrivateI2paConstructionSessionV1) {
    session.derivation_profile = session.derivation_profile.clone().with_invocation_v2();
    session.limits.source_canonical_bytes = 1_073_741_824;
    session.limits.canonical_output_bytes = 1_073_741_824;
    session.limits.canonical_ordering_work = 1_073_741_824;
    session.limits.reconstruction_work = 1_073_741_824;
    session.limits.aggregate_work = 4_294_967_296;
}

fn print_request(id: &str, fields: &str) {
    println!("C4S4_E45_REQUEST id={id} {fields}");
}

fn print_observations(id: &str, snapshot: &Snapshot) {
    let mut runs = 0;
    for (index, run) in snapshot.runs.iter().enumerate() {
        let Some(run) = run else { continue };
        runs += 1;
        let result = match &run.result {
            RunResult::Entered => "Entered(refused at the entry debit)".to_string(),
            RunResult::Completed { invocations } => format!("Completed invocations={invocations}"),
            RunResult::Refused(text) => {
                format!("Refused({}) truncated={}", text.as_str(), text.truncated)
            }
        };
        println!(
            "C4S4_E45_RUN subject={id} run={index} order={} totals={} entry_charged={} result={result}",
            if run.reverse { "Reverse" } else { "Forward" },
            run.totals,
            run.entry_charged
        );
    }
    if runs == 0 {
        println!("C4S4_E45_RUN subject={id} native ordinary replay NOT REACHED");
    }
    for entry in snapshot.uses.iter().flatten() {
        println!(
            "C4S4_E45_USE subject={id} run={:?} owner={:?} path={:?} eval={:?} closure={:?} \
             transport={:?} construction={:?} node_signature={:?} declared={:?} \
             bootstrap={:?} stage={:?} outcome={:?}",
            entry.run,
            entry.owner,
            &entry.path[..entry.path_len.min(probe::PATH_CAPACITY)],
            entry.eval,
            entry.closure,
            entry.transport,
            entry.construction,
            entry.node_signature,
            entry.declared,
            entry.bootstrap,
            entry.stage,
            entry.outcome
        );
    }
    for edge in snapshot.edges.iter().flatten() {
        // CM:857-865 decides the protocol transport first; CM:887-898 decides
        // the closed candidates construction first.
        let protocol_rule = if edge.transport.is_some() {
            "transport"
        } else if edge.construction.is_some() {
            "construction"
        } else if edge.node_signature.is_some() {
            "node-signature"
        } else {
            "inferred"
        };
        let target_rule = if edge.construction.is_some() {
            "construction"
        } else if edge.transport.is_some() {
            "transport"
        } else {
            "none"
        };
        println!(
            "C4S4_E45_V4EDGE subject={id} owner={:?} eval={:?} closure={:?} protocol={:?} \
             transport={:?} construction={:?} node_signature={:?} \
             protocol_rule=transport-first:{protocol_rule} \
             target_rule=construction-first:{target_rule}",
            edge.owner,
            edge.eval,
            edge.closure,
            edge.protocol,
            edge.transport,
            edge.construction,
            edge.node_signature
        );
    }
}

/// Runs one request with the collector, then again without it. The typed
/// projections must be equal, the collector-off run collects nothing, the
/// input source custody holds both times, and the collection checks pass
/// for the reach the typed outcome implies.
fn observe<R: PartialEq + std::fmt::Debug>(
    id: &str,
    run: impl Fn() -> (R, bool, bool),
) -> Snapshot {
    let session = probe::enable();
    let (with_value, with_custody, reached) = run();
    let snapshot = probe::snapshot();
    drop(session);
    let (without_value, without_custody, _) = run();
    assert_off(id);
    let reach = if reached {
        Reach::Required
    } else {
        Reach::Optional
    };
    let partial = assert_complete(id, &snapshot, reach);
    println!(
        "C4S4_E45_OUTCOME subject={id} projection={with_value:?} custody={with_custody}/{without_custody} \
         reach={reach:?} partial_payload={partial} runs={} uses={} v4_edges={}",
        snapshot.runs.iter().flatten().count(),
        snapshot.uses.iter().flatten().count(),
        snapshot.edges.iter().flatten().count()
    );
    print_observations(id, &snapshot);
    assert!(
        with_value == without_value,
        "{id}: equal typed projections with and without collection"
    );
    assert!(with_custody && without_custody, "{id}: source custody");
    snapshot
}

/// OOI facts from its fixture literal (usage_linearity_handoff_v5.rs:5486-5542)
/// and S3T's own reading of it (i2p_c4_slice3_tests.rs:756-773): the owner's
/// root is the one ordinary use, at the root path; its closure is the Fst
/// node, which declares the callback protocol by node signature.
fn ooi_facts(
    module: &MonoCatModule,
    owner: DefId,
) -> (MonoCatId, MonoCatId, CallableEntrySignatureId) {
    let eval = module.definitions[owner].root;
    let closure = ooi_closure(module, owner);
    assert!(matches!(module.graph.nodes[closure], MonoCatNode::CatFst));
    let declared = module.node_semantic_signatures[closure]
        .as_ref()
        .map(|signature| module.callable_signatures.objects[signature.target].clone());
    let Some(SemanticObject::Callable(protocol)) = declared else {
        panic!("OOI declares its closure by node signature");
    };
    (eval, closure, protocol)
}

/// B-S4P-2 calibration on the native OOI request, independent of A's output.
/// The replay worklist starts at the root (CO:1558-1560) and re-queues the
/// root Eval as its inputs gain output (CO:2073-2075), so each run visits the
/// one use one or more times: a visit before the closure has output
/// continues at stage Flow, and the last visit records the one invocation.
/// Every visit carries the literal owner, path, nodes, steps and protocol.
fn assert_ooi_calibration(label: &str, snapshot: &Snapshot, module: &MonoCatModule, owner: DefId) {
    let (eval, closure, protocol) = ooi_facts(module, owner);
    let mut runs = 0;
    for (index, run) in snapshot.runs.iter().enumerate() {
        let Some(run) = run else { continue };
        runs += 1;
        assert_eq!(
            run.result,
            RunResult::Completed { invocations: 1 },
            "{label}: run {index}"
        );
        let visits: Vec<_> = snapshot
            .uses
            .iter()
            .flatten()
            .filter(|entry| entry.run == Some(index))
            .collect();
        assert!(!visits.is_empty(), "{label}: run {index} visits its use");
        for entry in &visits {
            assert_eq!(
                (entry.owner, entry.eval, entry.closure),
                (owner, eval, closure),
                "{label}"
            );
            assert_eq!(entry.path_len, 0, "{label}: the root path");
            assert_eq!(
                entry.transport,
                Step::Absent,
                "{label}: no transport source"
            );
            assert_eq!(
                entry.construction,
                Step::Absent,
                "{label}: Fst is no construction"
            );
            assert_eq!(
                entry.node_signature,
                Step::Present(protocol),
                "{label}: node signature"
            );
            assert_eq!(entry.declared, Some(Some(protocol)), "{label}: declared");
            assert_eq!(
                entry.bootstrap,
                Step::NotReached,
                "{label}: A-3b not needed"
            );
            let lawful = match entry.outcome {
                UseOutcome::NoClosureOutput => entry.stage == UseStage::Flow,
                UseOutcome::Recorded {
                    protocol: recorded, ..
                } => recorded == protocol && entry.stage == UseStage::Done,
                UseOutcome::Entered => false,
            };
            assert!(
                lawful,
                "{label}: run {index} visit {:?} at {:?}",
                entry.outcome, entry.stage
            );
        }
        assert!(
            matches!(
                visits[visits.len() - 1].outcome,
                UseOutcome::Recorded { .. }
            ),
            "{label}: run {index} records at its last visit"
        );
        println!(
            "C4S4_CALIBRATION subject={label} run={index} order={} visits={:?}",
            if run.reverse { "Reverse" } else { "Forward" },
            visits.iter().map(|entry| entry.outcome).collect::<Vec<_>>()
        );
    }
    assert!(runs > 0, "{label}: at least one native ordinary run");
}

fn e45() {
    // N13 baseline: the raw OOI subject (usage_linearity_handoff_v5.rs:5486+,
    // i2p_c4_slice3_tests.rs:820-845), with its own original topology custody.
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let ooi_sources = h5::tests::sources(&ooi, &[(ooi_owner, 1)]);
    let original = if ooi.callable_topology.is_some() {
        "Some"
    } else {
        "None"
    };
    print_request(
        "N13-baseline/native",
        &format!(
            "label=raw source=h5::tests::open_ordinary_indirect_origin_fixture \
             sources=Fixture{{owner:1}} entrance=i2p_c4_slice3_tests.rs:366-393(native_forward) \
             derivation=Baseline compatibility=not-applicable(I1/A/B only) limits=I1/A/B defaults \
             original_topology={original}"
        ),
    );
    let native = observe("N13-baseline/native", || {
        let result = native_forward(&ooi, &ooi_sources);
        let reached = result.is_ok();
        // The module is only borrowed: custody holds by construction.
        (result, true, reached)
    });
    assert_ooi_calibration("N13-baseline/native", &native, &ooi, ooi_owner);
    print_request(
        "N13-baseline/owning",
        &format!(
            "label=raw source=h5::tests::open_ordinary_indirect_origin_fixture \
             mode=Fixture entrance=i2p_c4_slice3_tests.rs:918-955(prepare_owned) \
             profile=Baseline(default) compatibility=V1 limits=I2paLimitsV1::default \
             original_topology={original}"
        ),
    );
    observe("N13-baseline/owning", || {
        let owned = prepare_owned(ooi.clone(), vec![(ooi_owner, 1)], Mutation::None, None);
        project(
            owned.result,
            owned.before.module(),
            owned.before.structures(),
        )
    });

    // W1: the genuine two-origin weighting source and its owning entrance.
    print_request(
        "W1",
        &format!(
            "label=genuine source=c3_weighting_textual_tests.rs:17 text={W1_TEXT:?} \
             mode=Production entrance=PrivateI2paConstructionSessionV1::entry+w1_entry \
             original_topology=None (profile and limits: C4S4_E45_CONFIG)"
        ),
    );
    // One physical acquisition for both runs: the private I2PA reconstruction
    // witness embeds the parsed path, so two acquisitions differ without any
    // collector effect. Each run takes its own clone of the same typed program.
    let w1_typed = acquire_temporary(W1_TEXT);
    observe("W1", || prepare_entry("W1", w1_typed.clone(), w1_entry));

    // FC and the genuine scalar: the existing pinned accessor and the
    // unmodified owning entrance.
    for (id, name, source) in [
        (
            "FC",
            "forward_call",
            "i2p_source_eligibility.rs:38-43(tests/fixtures/lir/forward_call.loom)",
        ),
        (
            "ID-genuine/scalar",
            "textual_source_scalar",
            "i2p_source_eligibility.rs:32-37(tools/tests/semantic_boundary/textual_source_scalar.loom)",
        ),
    ] {
        print_request(
            id,
            &format!(
                "label=genuine source={source} mode=Production \
                 entrance=PrivateI2paConstructionSessionV1::entry(unmodified) \
                 original_topology=None (profile and limits: C4S4_E45_CONFIG)"
            ),
        );
        observe(id, || {
            prepare_entry(id, source_eligibility_positive(name), default_entry)
        });
    }

    // MA: make_adder.loom through the unmodified owning entrance.
    print_request(
        "MA",
        &format!(
            "label=genuine source={MA_PATH} text={MA_TEXT:?} mode=Production \
             entrance=PrivateI2paConstructionSessionV1::entry(unmodified, i2p_source_eligibility.rs:1309) \
             original_topology=None (profile and limits: C4S4_E45_CONFIG)"
        ),
    );
    observe("MA", || {
        prepare_entry("MA", acquire_fixture(MA_PATH, MA_TEXT), default_entry)
    });

    // Open slots and separate obligations, never filled by stand-ins.
    print_request(
        "ID-raw",
        "status=NOT RUN missing=i3d_paired_inputs.rs:931-981 corpus() is private to \
         its module (mounted at i3d_comparison_tests.rs:288), outside this piece's paths",
    );
    print_request(
        "ID-genuine/initializer",
        "status=NOT RUN separate=i3d_source_entry_tests.rs:794+ real-inferred initializer entrance",
    );
    print_request(
        "N13-twins",
        "status=OPEN see LOOM_HS_CAP_NEXT_SCOPE_2026-10-05.md:143-148: equal-byte and \
         different-byte executable twins stay OPEN; no alias authority is invented here",
    );
    print_request(
        "parked-16384",
        "status=NOT RUN separate=i3a_tests.rs:696+,782-836 at current default scope",
    );
    print_request(
        "EI53",
        "status=NOT RUN separate=parked original large route",
    );
    println!(
        "C4S4_E45_NOT_RUN S4-FLOW'-provider M20-trace M20-guard C12 MATCH-classification \
         (absent at this source)"
    );
}

#[test]
fn c4s4_e45_current_ordinary_route_observations() {
    on_large_stack("c4s4_e45", e45);
}

// ---------------------------------------------------------------------------
// C-S4P-2: begun steps that refuse are Attempted; skipped steps stay NotReached
// ---------------------------------------------------------------------------

/// A minimal restatement of i2p_c4_slice3_tests/r1.rs:57-100 (private there):
/// inside the first entry to the named boundary only (r1.rs uses entry 0,
/// :910), Operation requests are bounded cumulatively by `limit`; the first
/// refusal sticks.
fn deny_window(
    name: &'static str,
    limit: usize,
) -> (
    AuthorityObservationV1,
    Rc<RefCell<(bool, usize, bool, usize)>>,
) {
    // (open, spent, denied, entries)
    let state = Rc::new(RefCell::new((false, 0usize, false, 0usize)));
    let charging = Rc::clone(&state);
    let marking = Rc::clone(&state);
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        let mut w = charging.borrow_mut();
        if w.0 && kind == AuthorityWorkV1::Operation {
            if w.1 + amount > limit {
                w.2 = true;
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "S4-PROBE-01 step window",
                    limit,
                });
            }
            w.1 += amount;
        }
        Ok(())
    })
    .with_operation_boundary(move |label, after| {
        if label == name {
            let mut w = marking.borrow_mut();
            if after {
                w.0 = false;
            } else {
                w.0 = w.3 == 0;
                w.3 += 1;
            }
        }
    });
    (observer, state)
}

fn steps(
    entry: &probe::OrdinaryUse,
) -> (
    Step<DefId>,
    Step<(DefId, CallableEntrySignatureId)>,
    Step<CallableEntrySignatureId>,
) {
    (entry.transport, entry.construction, entry.node_signature)
}

fn attempted_steps() {
    let (ooi, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let (_, _, protocol) = ooi_facts(&ooi, owner);
    let checked = census_walk(&ooi);
    let sources = h5::tests::sources(&ooi, &[(owner, 1)]);
    let products = native_route(&ooi, &sources, Some(&checked))
        .unwrap_or_else(|failure| panic!("OOI native route: {failure:?}"));
    // r1.rs:1069-1073: the A-3a requests on OOI, each in A ordinary forward.
    for (boundary, amount, stage, denied_steps) in [
        (
            "c4 protocol base",
            16,
            UseStage::Base,
            (Step::NotReached, Step::NotReached, Step::NotReached),
        ),
        (
            "c4 protocol probe",
            1,
            UseStage::TransportProbe,
            (Step::Attempted, Step::NotReached, Step::NotReached),
        ),
        (
            "c4 protocol node",
            4,
            UseStage::NodeProtocol,
            (Step::Absent, Step::Absent, Step::Attempted),
        ),
    ] {
        for limit in [amount, amount - 1] {
            let (observer, window) = deny_window(boundary, limit);
            let session = probe::enable();
            let result = origin::derive_ordinary_origin_replay_totals_observed(
                &ooi,
                &products.shadow,
                Some(&checked),
                &observer,
            );
            let snapshot = probe::snapshot();
            drop(session);
            let label = format!("OOI {boundary} limit={limit}");
            let uses: Vec<_> = snapshot.uses.iter().flatten().collect();
            assert!(!uses.is_empty(), "{label}: the use is visited");
            if limit == amount {
                // The window bounds the first visit only; later visits of the
                // same use (see assert_ooi_calibration) are not windowed.
                assert!(
                    matches!(&result, Ok(replay) if *replay == products.ordinary),
                    "{label}: exact window admits"
                );
                assert_complete(&label, &snapshot, Reach::Required);
                assert_eq!(
                    steps(uses[0]),
                    (Step::Absent, Step::Absent, Step::Present(protocol)),
                    "{label}: first visit"
                );
            } else {
                assert_eq!(uses.len(), 1, "{label}: the first visit refuses");
                assert_eq!(
                    result,
                    Err(I2bOriginError::Identity(
                        h5::I1Error::ObservationInterrupted
                    )),
                    "{label}"
                );
                assert!(window.borrow().2, "{label}: the window denied");
                assert_complete(&label, &snapshot, Reach::Optional);
                assert_eq!(uses[0].outcome, UseOutcome::Entered, "{label}");
                assert_eq!(uses[0].stage, stage, "{label}: refusing stage");
                assert_eq!(
                    steps(uses[0]),
                    denied_steps,
                    "{label}: begun step is Attempted"
                );
            }
            println!(
                "C4S4_STEP subject=OOI boundary={boundary:?} limit={limit} stage={:?} steps={:?} outcome={:?}",
                uses[0].stage,
                steps(uses[0]),
                uses[0].outcome
            );
        }
    }
    // A step truly skipped by precedence stays NotReached: on CA the
    // construction decides, so the node step is never begun.
    let (ca, ca_owner, _, _) = super::super::c4_slice3_two_build::ca(false);
    let ca_sources = h5::tests::sources(&ca, &[(ca_owner, 1)]);
    let session = probe::enable();
    let result = native_forward(&ca, &ca_sources);
    let snapshot = probe::snapshot();
    drop(session);
    assert!(result.is_ok(), "CA native route: {result:?}");
    assert_complete("CA", &snapshot, Reach::Required);
    let uses: Vec<_> = snapshot.uses.iter().flatten().collect();
    assert!(
        uses.iter()
            .any(|entry| matches!(entry.construction, Step::Present(_))),
        "CA: a use whose construction decides (r1.rs:1100-1110)"
    );
    for entry in uses {
        if matches!(entry.construction, Step::Present(_)) {
            assert_eq!(
                entry.node_signature,
                Step::NotReached,
                "CA: node step skipped"
            );
        }
        println!(
            "C4S4_STEP subject=CA stage={:?} steps={:?} outcome={:?}",
            entry.stage,
            steps(entry),
            entry.outcome
        );
    }
}

#[test]
fn c4s4_attempted_steps_are_not_reported_as_skipped() {
    on_large_stack("c4s4_steps", attempted_steps);
}

// ---------------------------------------------------------------------------
// C-S4P-2 (R3): CA's construction window; a refused site rule is Attempted
// ---------------------------------------------------------------------------

/// Codex C's C-S4P-2 re-check: CA's construction boundary, the site rule's
/// one Operation 40 debit (r1.rs:1100-1109, c4_source_scan.rs:529-570), in
/// A ordinary forward with the collector on. CA's literal (two_build.rs:346-441)
/// gives the use's owner, its Curry closure and the helper's declared
/// protocol; it has no transport source and no node signature on the Curry.
/// At 40 the replay admits and equals the native route's, and the first
/// visit decides by construction. At 39 the first visit refuses at the site
/// rule's debit, the window's first request: construction Attempted, node
/// NotReached.
fn construction_window() {
    let (ca, owner, helper, curry) = super::super::c4_slice3_two_build::ca(false);
    let protocol =
        ca.callable_signatures.by_definition[helper].expect("CA declares its helper's protocol");
    let checked = census_walk(&ca);
    let sources = h5::tests::sources(&ca, &[(owner, 1)]);
    let products = native_route(&ca, &sources, Some(&checked))
        .unwrap_or_else(|failure| panic!("CA native route: {failure:?}"));
    let boundary = "c4 protocol construction";
    for limit in [40, 39] {
        let (observer, window) = deny_window(boundary, limit);
        let session = probe::enable();
        let result = origin::derive_ordinary_origin_replay_totals_observed(
            &ca,
            &products.shadow,
            Some(&checked),
            &observer,
        );
        let snapshot = probe::snapshot();
        drop(session);
        let label = format!("CA {boundary} limit={limit}");
        let uses: Vec<_> = snapshot.uses.iter().flatten().collect();
        assert!(!uses.is_empty(), "{label}: the use is visited");
        assert_eq!(
            (uses[0].owner, uses[0].closure),
            (owner, curry),
            "{label}: the CA use"
        );
        let (_, spent, denied, _) = *window.borrow();
        if limit == 40 {
            assert!(
                matches!(&result, Ok(replay) if *replay == products.ordinary),
                "{label}: exact window admits"
            );
            assert!(!denied && spent == 40, "{label}: the site rule's one debit");
            assert_complete(&label, &snapshot, Reach::Required);
            assert_eq!(
                steps(uses[0]),
                (
                    Step::Absent,
                    Step::Present((helper, protocol)),
                    Step::NotReached
                ),
                "{label}: the first visit decides by construction"
            );
            assert_eq!(uses[0].declared, Some(Some(protocol)), "{label}: declared");
        } else {
            assert_eq!(uses.len(), 1, "{label}: the first visit refuses");
            assert_eq!(
                result,
                Err(I2bOriginError::Identity(
                    h5::I1Error::ObservationInterrupted
                )),
                "{label}"
            );
            assert!(
                denied && spent == 0,
                "{label}: the window's first request refused"
            );
            assert_complete(&label, &snapshot, Reach::Optional);
            let runs: Vec<_> = snapshot.runs.iter().flatten().collect();
            assert!(
                runs.len() == 1
                    && runs[0].entry_charged
                    && matches!(runs[0].result, RunResult::Refused(_)),
                "{label}: one charged run, refused inside its use"
            );
            assert_eq!(uses[0].outcome, UseOutcome::Entered, "{label}");
            assert_eq!(
                uses[0].stage,
                UseStage::Construction,
                "{label}: refusing stage"
            );
            assert_eq!(
                steps(uses[0]),
                (Step::Absent, Step::Attempted, Step::NotReached),
                "{label}: begun step is Attempted"
            );
            assert_eq!(uses[0].declared, None, "{label}: nothing declared");
        }
        println!(
            "C4S4_STEP subject=CA boundary={boundary:?} limit={limit} stage={:?} steps={:?} outcome={:?}",
            uses[0].stage,
            steps(uses[0]),
            uses[0].outcome
        );
    }
}

#[test]
fn c4s4_ca_construction_refusal_is_attempted() {
    on_large_stack("c4s4_construction", construction_window);
}

// ---------------------------------------------------------------------------
// Collector-off control
// ---------------------------------------------------------------------------

#[test]
fn c4s4_probe_collector_off_records_nothing() {
    on_large_stack("c4s4_off", || {
        let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
        let sources = h5::tests::sources(&module, &[(owner, 1)]);
        // Off by default: the native route reaches every seam and collects nothing.
        let off_result = native_forward(&module, &sources);
        assert_off("default");
        {
            let _session = probe::enable();
            let on_result = native_forward(&module, &sources);
            assert!(on_result == off_result, "the seams change no result");
            let snapshot = probe::snapshot();
            assert_complete("on", &snapshot, Reach::Required);
            assert_ooi_calibration("on", &snapshot, &module, owner);
        }
        // Ending the session clears and disables the collector.
        assert_off("after");
    });
}

// ---------------------------------------------------------------------------
// S4-M1-DELTA-01: component reach of the two existing, previously unreached frames
// ---------------------------------------------------------------------------

// These bounded component inputs are actual CM trees, not textual-source
// admission or successor types. The seams and all helper implementations stay
// unchanged. Native measurements and controls are NOT RUN at proposal delivery.
fn m1_delta_limits(worklist_steps: usize, memberships: usize) -> cm::CandidateFlowLimits {
    cm::CandidateFlowLimits {
        coordinates: 32,
        worklist_steps,
        memberships,
        union_insertions: 0,
        candidates_per_set: 1,
    }
}

fn m1_delta_callables() -> (cm::CandidateFlowTree, cm::CandidateFlowTree) {
    let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let protocol = cm::definition_protocol(&module, owner).unwrap();
    let closed = cm::CandidateFlowTree::closed(
        protocol,
        owner,
        &mut cm::CandidateMembershipBudget::new(m1_delta_limits(1, 1)),
    )
    .unwrap();
    let open = cm::CandidateFlowTree::Callable {
        protocol,
        knowledge: cm::CandidateKnowledgeState::Open,
    };
    (closed, open)
}

fn m1_delta_snapshot(label: &str, snapshot: &Snapshot, reached: &[FrameSite]) {
    assert!(!assert_complete(label, snapshot, Reach::Optional));
    assert!(
        snapshot.runs.iter().all(Option::is_none)
            && snapshot.uses.iter().all(Option::is_none)
            && snapshot.edges.iter().all(Option::is_none),
        "{label}: component calls acquire no ordinary-route authority"
    );
    assert_eq!(snapshot.frames.iter().flatten().count(), reached.len());
    for site in FrameSite::ALL {
        let measured = snapshot.frames[site.slot()];
        assert_eq!(
            measured.is_some(),
            reached.contains(&site),
            "{label}: {site:?}"
        );
        let Some(layout) = measured else { continue };
        let (helper, inventory): (&str, probe::Inventory) = match site {
            FrameSite::OpenCallableLeaves => (
                "open_callable_leaves",
                &[
                    ("Visit", "0", stringify!(&CandidateFlowTree)),
                    ("FinishProduct", "0", stringify!(usize)),
                    ("FinishSum", "0", stringify!(usize)),
                ],
            ),
            FrameSite::OpenFlattenedProductSuffix => (
                "open_flattened_product_suffix",
                &[
                    ("Visit", "0", stringify!(&CandidateFlowTree)),
                    ("FinishProduct", "0", stringify!(usize)),
                ],
            ),
            FrameSite::CandidateMaterializer | FrameSite::SemanticMaterializer => continue,
        };
        assert_eq!(
            layout.identity,
            format!(
                "{}::{helper}::Frame<'_>",
                std::any::type_name::<cm::CandidateFlowTree>()
            ),
            "{label}: actual lexical type"
        );
        assert_eq!(
            layout.inventory, inventory,
            "{label}: exact fields, no missing/duplicate rows"
        );
        assert!(layout.size > 0 && layout.align.is_power_of_two());
        assert!(layout.worklist_header > 0);
    }
}

fn m1_delta_print(site: FrameSite, layout: probe::FrameLayout) {
    println!(
        "C4S4_M1_DELTA_FRAME site={site:?} identity={} size={} align={} worklist_header={}",
        layout.identity, layout.size, layout.align, layout.worklist_header
    );
    for (variant, field, ty) in layout.inventory {
        println!("C4S4_M1_DELTA_FIELD site={site:?} variant={variant} field={field} type={ty}");
    }
    println!(
        "C4S4_M1_DELTA_BORROW site={site:?} rust_type={} size={} align={} referent=C01/CandidateFlowTree",
        std::any::type_name::<&cm::CandidateFlowTree>(),
        size_of::<&cm::CandidateFlowTree>(),
        align_of::<&cm::CandidateFlowTree>()
    );
    println!(
        "C4S4_M1_DELTA_SCOPE component layout only; successor types and final Join dependency OPEN"
    );
}

fn m1_delta_open(
    input: &cm::CandidateFlowTree,
    limit: usize,
) -> (
    Result<cm::CandidateFlowTree, cm::CallableMaterializationError>,
    usize,
) {
    let mut budget = cm::CandidateFlowBudget::new(m1_delta_limits(limit, 0));
    let result = input.open_callable_leaves(&mut budget);
    assert_eq!(budget.coordinates, 0);
    (result, budget.worklist_steps)
}

#[test]
fn c4s4_m1_open_callable_leaves_actual_frame() {
    assert_off("open delta start");
    let (closed, open) = m1_delta_callables();
    let input = cm::CandidateFlowTree::Product(Box::new([
        closed.clone(),
        cm::CandidateFlowTree::Sum(Box::new([
            cm::CandidateFlowTree::NonCallable,
            closed.clone(),
        ])),
        cm::CandidateFlowTree::Product(Box::new([])),
        cm::CandidateFlowTree::Sum(Box::new([])),
    ]));
    let expected = cm::CandidateFlowTree::Product(Box::new([
        open.clone(),
        cm::CandidateFlowTree::Sum(Box::new([cm::CandidateFlowTree::NonCallable, open])),
        cm::CandidateFlowTree::Product(Box::new([])),
        cm::CandidateFlowTree::Sum(Box::new([])),
    ]));
    let cases = [
        (
            "valid-empty-product",
            cm::CandidateFlowTree::Product(Box::new([])),
            2,
            2,
            Ok(cm::CandidateFlowTree::Product(Box::new([]))),
        ),
        (
            "valid-empty-sum",
            cm::CandidateFlowTree::Sum(Box::new([])),
            2,
            2,
            Ok(cm::CandidateFlowTree::Sum(Box::new([]))),
        ),
        (
            "valid-nonempty-exact-work",
            input.clone(),
            11,
            11,
            Ok(expected),
        ),
        (
            "one-short-work",
            input,
            10,
            10,
            Err(cm::CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 10 }),
        ),
        (
            "zero-work",
            closed,
            0,
            0,
            Err(cm::CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 0 }),
        ),
    ];
    let mut measured = None;
    for (label, input, limit, steps, expected) in cases {
        let before = input.clone();
        let off = m1_delta_open(&input, limit);
        assert_eq!(
            off,
            (expected, steps),
            "{label}: expected result and admitted work"
        );
        assert_eq!(input, before, "{label}: off custody");
        assert_off(label);
        let session = probe::enable();
        let on = m1_delta_open(&input, limit);
        let snapshot = probe::snapshot();
        drop(session);
        assert_off(label);
        assert_eq!(
            on, off,
            "{label}: collector changes neither result nor budget"
        );
        assert_eq!(input, before, "{label}: on custody");
        m1_delta_snapshot(label, &snapshot, &[FrameSite::OpenCallableLeaves]);
        let layout = snapshot.frames[FrameSite::OpenCallableLeaves.slot()].unwrap();
        if let Some(previous) = measured {
            assert_eq!(previous, layout, "{label}: one consistent layout slot");
        } else {
            measured = Some(layout);
        }
        println!(
            "C4S4_M1_DELTA_DRIVER site=OpenCallableLeaves case={label} work_limit={limit} steps={} outcome={:?} collector_on_off=equal custody=equal",
            off.1, off.0
        );
    }
    m1_delta_print(FrameSite::OpenCallableLeaves, measured.unwrap());
}

fn m1_delta_flatten(
    input: &cm::CandidateFlowTree,
    captures: usize,
    work: usize,
    members: usize,
) -> (
    Result<cm::CandidateFlowTree, cm::CallableMaterializationError>,
    usize,
    usize,
    usize,
) {
    let limits = m1_delta_limits(work, members);
    let mut budget = cm::CandidateFlowBudget::new(limits);
    let mut memberships = cm::CandidateMembershipBudget::new(limits);
    let mut paths = cm::StructuralPathBudget::new(8);
    let result = input.open_flattened_product_suffix(
        captures,
        &mut budget,
        DefId::new(0),
        &[],
        &mut paths,
        &mut memberships,
    );
    assert_eq!(budget.coordinates, 0);
    assert_eq!(memberships.union_insertions, 0);
    (
        result,
        budget.worklist_steps,
        memberships.memberships,
        paths.used,
    )
}

#[test]
fn c4s4_m1_open_flattened_suffix_actual_frame() {
    assert_off("flatten delta start");
    let (closed, open) = m1_delta_callables();
    let singleton = cm::CandidateFlowTree::Product(Box::new([closed.clone()]));
    let prefix = cm::CandidateFlowTree::Sum(Box::new([
        closed.clone(),
        cm::CandidateFlowTree::NonCallable,
    ]));
    let nested = cm::CandidateFlowTree::Product(Box::new([
        prefix.clone(),
        cm::CandidateFlowTree::Product(Box::new([closed.clone()])),
    ]));
    let opened = cm::CandidateFlowTree::Product(Box::new([
        prefix,
        cm::CandidateFlowTree::Product(Box::new([open.clone()])),
    ]));
    let shape_error = || cm::CallableMaterializationError::CandidateFlowShapeMismatch {
        definition: DefId::new(0),
        path: Box::new([]),
    };
    let suffix = &[FrameSite::OpenFlattenedProductSuffix][..];
    let both = &[
        FrameSite::OpenCallableLeaves,
        FrameSite::OpenFlattenedProductSuffix,
    ][..];
    let cases = [
        (
            "valid-nonempty-no-captures",
            singleton.clone(),
            0,
            4,
            0,
            4,
            0,
            both,
            Ok(cm::CandidateFlowTree::Product(Box::new([open.clone()]))),
        ),
        (
            "valid-empty-child",
            cm::CandidateFlowTree::Product(Box::new([
                cm::CandidateFlowTree::Product(Box::new([])),
                closed,
            ])),
            0,
            6,
            0,
            6,
            0,
            both,
            Ok(cm::CandidateFlowTree::Product(Box::new([
                cm::CandidateFlowTree::Product(Box::new([])),
                open,
            ]))),
        ),
        (
            "valid-nonempty-sum-capture-exact",
            nested.clone(),
            1,
            7,
            1,
            7,
            1,
            both,
            Ok(opened),
        ),
        (
            "empty-root-refused-after-seam",
            cm::CandidateFlowTree::Product(Box::new([])),
            0,
            2,
            0,
            2,
            0,
            suffix,
            Err(shape_error()),
        ),
        (
            "wrong-root-refused-before-seam",
            cm::CandidateFlowTree::NonCallable,
            0,
            0,
            0,
            0,
            0,
            &[][..],
            Err(shape_error()),
        ),
        (
            "all-captures-refused-after-seam",
            singleton,
            1,
            3,
            1,
            3,
            1,
            suffix,
            Err(shape_error()),
        ),
        (
            "one-short-work",
            nested.clone(),
            1,
            6,
            1,
            6,
            1,
            both,
            Err(cm::CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 6 }),
        ),
        (
            "one-short-membership",
            nested,
            1,
            7,
            0,
            2,
            0,
            suffix,
            Err(cm::CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 0 }),
        ),
    ];
    let mut measured = None;
    for (label, input, captures, work, members, steps, copied, reached, expected) in cases {
        let before = input.clone();
        let off = m1_delta_flatten(&input, captures, work, members);
        assert_eq!(
            off,
            (expected, steps, copied, 0),
            "{label}: result and admitted charges"
        );
        assert_eq!(input, before, "{label}: off custody");
        assert_off(label);
        let session = probe::enable();
        let on = m1_delta_flatten(&input, captures, work, members);
        let snapshot = probe::snapshot();
        drop(session);
        assert_off(label);
        assert_eq!(
            on, off,
            "{label}: collector changes neither result nor budgets"
        );
        assert_eq!(input, before, "{label}: on custody");
        m1_delta_snapshot(label, &snapshot, reached);
        if let Some(layout) = snapshot.frames[FrameSite::OpenFlattenedProductSuffix.slot()] {
            if let Some(previous) = measured {
                assert_eq!(previous, layout, "{label}: one consistent layout slot");
            } else {
                measured = Some(layout);
            }
        }
        println!(
            "C4S4_M1_DELTA_DRIVER site=OpenFlattenedProductSuffix case={label} capture_components={captures} work_limit={work} membership_limit={members} steps={} memberships={} path_ordinals={} outcome={:?} collector_on_off=equal custody=equal",
            off.1, off.2, off.3, off.0
        );
    }
    m1_delta_print(FrameSite::OpenFlattenedProductSuffix, measured.unwrap());
}
