//! CB-WRITE-05: C4 Slice 1 B1/B2/W1 owning rejection and recovery controls.
//!
//! Every control runs through the real private P owner. Expected values are
//! the independent source operands of the R-W2 literal graph and the G-W1
//! textual fixture, never replayed meter totals or returned catalogue values.
//! Exact/one-short resource allowances and wrapper prefixes remain Codex A's;
//! nothing here claims those controls. Component-only corruption elsewhere is
//! not P custody evidence.
use super::super::super::b12_boundary::WeightField;
use super::super::b12::{CensusPart, CensusTamper};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5 as h5;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use crate::compiler::semantic_signature;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use cranelift_entity::EntityRef;
use h5::i2b_candidate_origin::{self as origin, OriginAwareCandidateKnowledgeV1};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

// R-W2 independent source expectation (CARD.md:49-51; entry pack CONTROLS.md:7
// and PAPER_OPERANDS.json "W2"). The fixture adds helper DefId0, then owner
// DefId1; its own add_definition assertion and the returned owner bind them.
const RW2_HELPER: usize = 0;
const RW2_OWNER: usize = 1;
const RW2_DEFINITIONS: usize = 2;
const RW2_ORD: [usize; RW2_DEFINITIONS] = [0, 0];
const RW2_TRAV: [usize; RW2_DEFINITIONS] = [0, 3];
const RW2_LOCAL: [usize; RW2_DEFINITIONS] = [0, 2];
const RW2_HELPERS: [usize; RW2_DEFINITIONS] = [2, 0];
const RW2_CURRENT: [usize; RW2_DEFINITIONS] = [0, 0];
const RW2_TOTAL: usize = 3;
const RW2_OCCURRENCES: usize = 35;
const RW2_PATH_ELEMENTS: usize = 140;
const RW2_MAXIMUM_DEPTH: usize = 7;
const RW2_DIRECT_CALLS: usize = 0;
const RW2_ITERATIONS: usize = 0;
const RW2_CURRENT_CLOSURES: usize = 0;
/// c-prime(owner) = K-prime(owner) = 2; traversal origin lengths 1, 1, 2.
const RW2_WEIGHT: u64 = 2;
const RW2_JOINED_PATH: [u16; 4] = [0, 1, 1, 0];

/// G-W1 genuine text (the same source as C3T's W1 control).
const GW1: &str = "fn{main, {}, let{q, recur{10}, add{q{2}, q{3}}}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
/// Generated let helper: c-prime = K-prime = 1; two uses with one origin each.
const GW1_WEIGHT: u64 = 1;

struct Run {
    result: PrivateI2paPrepareResultV1,
    before: SemanticallyTypedMonoCatProgram,
    trace: Rc<RefCell<Trace>>,
    terminal: Rc<RefCell<Option<I2paReadinessCountersV1>>>,
}

fn rw2_ordinals(module: &MonoCatModule) -> Vec<(DefId, u32)> {
    module
        .definitions
        .keys()
        .enumerate()
        .map(|(ordinal, definition)| {
            (
                definition,
                u32::try_from(ordinal).expect("fixture ordinal fits u32"),
            )
        })
        .collect()
}

fn rw2_source() -> (MonoCatModule, DefId) {
    let (module, owner) = h5::tests::occurrence_origin_fixture(0);
    assert_eq!(
        owner,
        DefId::new(RW2_OWNER),
        "fixture authority names the owner"
    );
    assert_eq!(module.definitions.len(), RW2_DEFINITIONS);
    (module, owner)
}

/// Real P owner with the original V4 topology retained by the source, the
/// default fixture limits and only the selected test mutation.
fn run_rw2(mutation: Mutation) -> Run {
    let (module, _) = rw2_source();
    let ordinals = rw2_ordinals(&module);
    let source = typed_preserving_original(module);
    let before = source.clone();
    assert!(
        before.module().callable_topology.is_some(),
        "R-W2 carries an original topology for the restoration check"
    );
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    let options = Options {
        mutation,
        ..Options::default()
    };
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let result = session.prepare();
    Run {
        result,
        before,
        trace,
        terminal,
    }
}

/// The immediate rejected P owner (CARD.md:37-41), using the existing owning
/// preservation helper unchanged: original topology bytes and every source
/// association restored, nothing published, and the spent prefix retained.
fn rejected_owner(run: Run) -> (I2paErrorV1, Trace) {
    let Run {
        result,
        before,
        trace,
        terminal,
    } = run;
    let PrivateI2paPrepareResultV1::Rejected(failure) = result else {
        panic!("an owning tamper was admitted");
    };
    assert_eq!(
        failure.stage,
        I2paFailureStageV1::FrozenSourceDerivation,
        "{:?}",
        failure.error
    );
    assert!(
        failure.blocked.is_none(),
        "no blocked authority is published"
    );
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert_eq!(
        failure
            .source
            .module()
            .callable_topology
            .as_ref()
            .map(|topology| topology.canonical_bytes().to_vec()),
        before
            .module()
            .callable_topology
            .as_ref()
            .map(|topology| topology.canonical_bytes().to_vec()),
        "the original topology is restored, not the fresh one"
    );
    let counters = terminal
        .borrow()
        .expect("the rejected owner's meter records its terminal counters");
    assert!(counters.reconstruction_work > 0, "prior work stays spent");
    assert!(counters.aggregate_work >= counters.reconstruction_work);
    let trace = trace.borrow().clone();
    (failure.error, trace)
}

/// B1/B2 refuse inside the early census handoff: the B12 admission was spent,
/// and nothing after the checker ran.
fn assert_refused_in_early_census(trace: &Trace) {
    assert!(
        trace.b12_authorizer_operand.is_some(),
        "early admission was spent"
    );
    assert!(
        trace.computed.is_none(),
        "no acquisition catalogue was evaluated"
    );
    assert!(!trace.checked);
    assert!(trace.authorizer_operand.is_none());
    assert!(!trace.protected_entered);
    assert!(!trace.frozen_inputs_derived);
    assert!(!trace.prospective_derived);
    assert!(trace.post_d_operand.is_none());
}

/// W1 refuses at the direct post-A boundary: acquisition, the checked copy
/// and the reservation completed; F was not produced and B/D never ran. The
/// boundary returns before B's subject derivation (i2p_private_candidate.rs
/// derive_frozen_source_inputs: b12_boundary::check precedes the subjects).
fn assert_refused_at_post_a(trace: &Trace) {
    assert!(trace.computed.is_some());
    assert!(
        trace.checked,
        "weights were copied from the checked catalogue"
    );
    assert!(trace.authorizer_operand.is_some());
    assert!(trace.protected_entered);
    assert!(
        !trace.frozen_inputs_derived,
        "F production stopped at the boundary"
    );
    assert!(!trace.prospective_derived, "D was not entered");
    assert!(trace.post_d_operand.is_none());
}

fn census_mismatch(
    array: CensusPart,
    owner: Option<DefId>,
    expected: usize,
    actual: usize,
) -> I2paErrorV1 {
    I2paErrorV1::B12CensusMismatch {
        array,
        owner,
        expected,
        actual,
    }
}

fn one_more(value: usize) -> usize {
    value.checked_add(1).expect("small fixture value")
}

#[test]
fn c4_rw2_unmutated_baseline_passes_census_and_post_a_boundary() {
    let run = run_rw2(Mutation::None);
    let trace = run.trace.borrow().clone();
    assert!(trace.b12_authorizer_operand.is_some());
    assert!(
        trace.computed.is_some(),
        "the independent census comparison accepted the unmutated producer"
    );
    assert!(trace.checked && trace.protected_entered);
    assert!(
        trace.frozen_inputs_derived,
        "the post-A count, containment and weight checks accepted it"
    );
    match &run.result {
        PrivateI2paPrepareResultV1::Prepared(_) => {}
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            // A later known refusal stays later; it is not one of these
            // owning errors and is not replaced by an earlier failure.
            assert!(
                !matches!(
                    failure.error,
                    I2paErrorV1::B12CensusMismatch { .. }
                        | I2paErrorV1::B12WeightViolation { .. }
                        | I2paErrorV1::B12CountMismatch { .. }
                        | I2paErrorV1::ReservationUniverseViolation { .. }
                ),
                "{:?}",
                failure.error
            );
        }
    }
    let outcome = match &run.result {
        PrivateI2paPrepareResultV1::Prepared(_) => "prepared".to_string(),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            format!(
                "rejected stage={:?} error={:?}",
                failure.stage, failure.error
            )
        }
    };
    println!("C4_OWNING_RW2_BASELINE outcome={outcome} trace={trace:?}");
}

#[test]
fn c4_b1_rw2_each_field_increment_names_its_selector_and_restores_the_owner() {
    let owner = Some(DefId::new(RW2_OWNER));
    let helper = Some(DefId::new(RW2_HELPER));
    // Twelve classes: five arrays, total and six scalars. Zero-valued fields
    // (ord, current and three scalars) exercise zero-to-one.
    let cases = [
        (CensusPart::Ordinary, RW2_OWNER, owner, RW2_ORD[RW2_OWNER]),
        (CensusPart::Traversal, RW2_OWNER, owner, RW2_TRAV[RW2_OWNER]),
        (
            CensusPart::Current,
            RW2_OWNER,
            owner,
            RW2_CURRENT[RW2_OWNER],
        ),
        (CensusPart::Local, RW2_OWNER, owner, RW2_LOCAL[RW2_OWNER]),
        (
            CensusPart::Helpers,
            RW2_HELPER,
            helper,
            RW2_HELPERS[RW2_HELPER],
        ),
        (CensusPart::Total, 0, None, RW2_TOTAL),
        (CensusPart::Occurrences, 0, None, RW2_OCCURRENCES),
        (CensusPart::PathElements, 0, None, RW2_PATH_ELEMENTS),
        (CensusPart::MaximumDepth, 0, None, RW2_MAXIMUM_DEPTH),
        (CensusPart::DirectCalls, 0, None, RW2_DIRECT_CALLS),
        (CensusPart::Iterations, 0, None, RW2_ITERATIONS),
        (CensusPart::CurrentClosures, 0, None, RW2_CURRENT_CLOSURES),
    ];
    for (part, index, locus, expected) in cases {
        let run = run_rw2(Mutation::B12Census(CensusTamper::Increment {
            part,
            owner: index,
        }));
        let (error, trace) = rejected_owner(run);
        assert_eq!(
            error,
            census_mismatch(part, locus, expected, one_more(expected)),
            "{part:?}"
        );
        assert_refused_in_early_census(&trace);
    }
}

#[test]
fn c4_b1_rw2_short_and_long_arrays_refuse_before_any_value_comparison() {
    // A trailing zero leaves the equal prefix unchanged; a missing last cell
    // leaves a shorter equal prefix. Neither may pass as an equal zip.
    let shorter = RW2_DEFINITIONS.checked_sub(1).expect("two definitions");
    let longer = RW2_DEFINITIONS.checked_add(1).expect("two definitions");
    for part in [
        CensusPart::Ordinary,
        CensusPart::Traversal,
        CensusPart::Current,
        CensusPart::Local,
        CensusPart::Helpers,
    ] {
        for (grow, actual) in [(false, shorter), (true, longer)] {
            let run = run_rw2(Mutation::B12Census(CensusTamper::Length {
                part,
                longer: grow,
            }));
            let (error, trace) = rejected_owner(run);
            assert_eq!(
                error,
                census_mismatch(part, None, RW2_DEFINITIONS, actual),
                "{part:?} longer={grow}"
            );
            assert_refused_in_early_census(&trace);
        }
    }
}

#[test]
fn c4_b2_rw2_coherent_pairs_still_meet_the_independent_source_graph() {
    let owner = Some(DefId::new(RW2_OWNER));
    // ord[owner] with total: the array column is compared before total.
    let run = run_rw2(Mutation::B12Census(CensusTamper::OrdinaryWithTotal {
        owner: RW2_OWNER,
    }));
    let (error, trace) = rejected_owner(run);
    assert_eq!(
        error,
        census_mismatch(
            CensusPart::Ordinary,
            owner,
            RW2_ORD[RW2_OWNER],
            one_more(RW2_ORD[RW2_OWNER])
        )
    );
    assert_refused_in_early_census(&trace);
    // local[owner] with helpers[helper]: Local is compared before Helpers.
    let run = run_rw2(Mutation::B12Census(CensusTamper::LocalWithHelpers {
        owner: RW2_OWNER,
        helper: RW2_HELPER,
    }));
    let (error, trace) = rejected_owner(run);
    assert_eq!(
        error,
        census_mismatch(
            CensusPart::Local,
            owner,
            RW2_LOCAL[RW2_OWNER],
            one_more(RW2_LOCAL[RW2_OWNER])
        )
    );
    assert_refused_in_early_census(&trace);
}

/// Locate the joined use and its one arm by source path in the actual A
/// replay of the same source. The bounds (2, and lengths 1, 1, 2) are the
/// independent source operands; the replay supplies only the locus.
fn rw2_joined_use() -> (usize, u32) {
    let (module, owner) = rw2_source();
    let ordinals = rw2_ordinals(&module);
    let sources = h5::tests::sources(&module, &ordinals);
    let shadow = h5::derive_shadow(&module, &sources).unwrap();
    let replay = origin::derive_origin_replay(&module, &shadow).unwrap();
    let mut lengths = Vec::new();
    let mut joined = None;
    for (ordinal, invocation) in replay.invocations.iter().enumerate() {
        assert_eq!(
            invocation.owner_definition, owner,
            "only the owner traverses"
        );
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &invocation.candidates else {
            panic!("raw callback must remain closed");
        };
        assert_eq!(arms.len(), 1, "one helper arm per use");
        lengths.push(arms[0].origins.len());
        if invocation.structural_occurrence.as_ref() == &RW2_JOINED_PATH[..] {
            joined = Some((ordinal, arms[0].ordinal));
        }
    }
    lengths.sort_unstable();
    assert_eq!(lengths, [1, 1, 2], "source traversal sizes");
    joined.expect("joined source path")
}

#[test]
fn c4_w1_rw2_retained_k_and_c_two_to_one_refuse_at_post_a_before_b() {
    let owner = Some(DefId::new(RW2_OWNER));
    let (use_ordinal, arm) = rw2_joined_use();
    let reduced = RW2_WEIGHT.checked_sub(1).expect("weight two");
    // K-prime 2 -> 1: the joined arm's two origins exceed it.
    let run = run_rw2(Mutation::RetainedWeight {
        catalogue: false,
        owner: RW2_OWNER,
        from: RW2_WEIGHT,
        to: reduced,
    });
    let (error, trace) = rejected_owner(run);
    assert_eq!(
        error,
        I2paErrorV1::B12WeightViolation {
            field: WeightField::ArmOrigins,
            owner,
            ordinary: false,
            use_ordinal: Some(use_ordinal),
            arm: Some(arm),
            expected: reduced,
            actual: RW2_WEIGHT,
        }
    );
    assert_refused_at_post_a(&trace);
    // c-prime 2 -> 1: the joined use's total of two exceeds it.
    let run = run_rw2(Mutation::RetainedWeight {
        catalogue: true,
        owner: RW2_OWNER,
        from: RW2_WEIGHT,
        to: reduced,
    });
    let (error, trace) = rejected_owner(run);
    assert_eq!(
        error,
        I2paErrorV1::B12WeightViolation {
            field: WeightField::UseOrigins,
            owner,
            ordinary: false,
            use_ordinal: Some(use_ordinal),
            arm: None,
            expected: reduced,
            actual: RW2_WEIGHT,
        }
    );
    assert_refused_at_post_a(&trace);
}

/// The same finite text acquisition as C3T's W1 control, kept local because
/// that module's helper is private and outside this card's paths.
fn acquire_text(text: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    // Checked update: exhaustion fails here, before any directory exists.
    let id = NEXT
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .expect("temporary-directory counter exhausted");
    let dir =
        std::env::temp_dir().join(format!("loom_c4_owning_text_{}_{}", std::process::id(), id));
    std::fs::create_dir(&dir).unwrap();
    struct Owned(std::path::PathBuf);
    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = Owned(dir.clone());
    let path = dir.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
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

/// G-W1 through the real P owner with the existing owning fixture's settings
/// (C3T W1 prepare: entry profile, invocation v2 and its raised P limits).
fn run_gw1(typed: SemanticallyTypedMonoCatProgram, mutation: Mutation) -> Run {
    let before = typed.clone();
    let mut session = PrivateI2paConstructionSessionV1::entry(typed);
    session.derivation_profile = session.derivation_profile.with_invocation_v2();
    session.limits.source_canonical_bytes = 1_073_741_824;
    session.limits.canonical_output_bytes = 1_073_741_824;
    session.limits.canonical_ordering_work = 1_073_741_824;
    session.limits.reconstruction_work = 1_073_741_824;
    session.limits.aggregate_work = 4_294_967_296;
    let options = Options {
        profile: session.derivation_profile.clone(),
        mutation,
        ..Options::default()
    };
    let trace = options.trace.clone();
    let terminal = Rc::new(RefCell::new(None));
    session.reservation = Some(options);
    session.terminal = Some(terminal.clone());
    let result = session.prepare();
    Run {
        result,
        before,
        trace,
        terminal,
    }
}

/// Walk a structural occurrence path from the owner's root in child order,
/// the same addressing the post-A boundary uses.
fn occurrence_node(module: &MonoCatModule, owner: DefId, path: &[u16]) -> MonoCatId {
    let mut node = module.definitions[owner].root;
    for ordinal in path {
        let mut selected = None;
        let mut position = 0usize;
        module.graph.nodes[node].visit_children(|child| {
            if position == usize::from(*ordinal) {
                selected = Some(child);
            }
            position = position.checked_add(1).expect("child position");
        });
        node = selected.expect("structural occurrence stays inside its owner");
    }
    node
}

fn reaches_one_of(
    module: &MonoCatModule,
    start: MonoCatId,
    targets: &[MonoCatId],
) -> Option<MonoCatId> {
    let mut pending = vec![start];
    while let Some(node) = pending.pop() {
        if targets.contains(&node) {
            return Some(node);
        }
        module.graph.nodes[node].visit_children(|child| pending.push(child));
    }
    None
}

/// G-W1 diagnostic locus in the boundary's actual check order: every
/// traversal use, then every ordinary use, each in canonical replay order.
/// The replays come from P's own frozen-input producer for the same source,
/// EntryV1 mode, invocation-v2 rule and fresh topology, with no census, so
/// no boundary runs. The replay supplies only the coordinates; the 1-to-0
/// operands stay independent, and nothing is read from a returned error.
/// Returns the affected ordinary use ordinal and its one arm ordinal.
fn gw1_locus(
    typed: &SemanticallyTypedMonoCatProgram,
    owner: DefId,
    uses: &[MonoCatId],
) -> (usize, u32) {
    let mut module = typed.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let profile = SelectedProfile::entry().with_invocation_v2();
    let inputs = super::super::super::derive_frozen_source_inputs_with_census_observed(
        profile.mode(),
        profile.meet_rule(),
        &module,
        &PrivateI2paSourceModeV1::Production,
        &AuthorityObservationV1::disabled(),
        None,
    )
    .unwrap();
    assert!(
        inputs
            .traversal
            .invocations
            .iter()
            .all(|use_| use_.owner_definition != owner),
        "the generated helper has no traversal use, so ordinary uses come first for it"
    );
    let owned: Vec<_> = inputs
        .ordinary
        .invocations
        .iter()
        .enumerate()
        .filter(|(_, use_)| use_.owner_definition == owner)
        .collect();
    assert_eq!(
        owned.len(),
        2,
        "two ordinary uses of the generated let helper"
    );
    let mut bound = BTreeSet::new();
    let mut first = None;
    for (ordinal, use_) in owned {
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &use_.candidates else {
            panic!("each use is closed");
        };
        assert_eq!(arms.len(), 1, "one arm per use");
        assert_eq!(arms[0].origins.len(), 1, "one origin per use");
        // Source binding: each use's evaluation reads a distinct projection
        // of the one generated let binding.
        let node = occurrence_node(&module, owner, &use_.structural_occurrence);
        assert!(
            matches!(module.graph.nodes[node], MonoCatNode::CatEval { .. }),
            "an ordinary use is an evaluation"
        );
        let read = reaches_one_of(&module, node, uses).expect("the use reads the let binding");
        assert!(bound.insert(read), "the two uses are distinct source uses");
        if first.is_none() {
            first = Some((ordinal, arms[0].ordinal));
        }
    }
    first.expect("first affected use")
}

#[test]
fn c4_w1_gw1_retained_weight_one_to_zero_refuses_at_post_a_before_b() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let typed = acquire_text(GW1);
            let module = typed.module();
            assert_eq!(module.generated_let_bindings.len(), 1);
            let binding = &module.generated_let_bindings[0];
            assert_eq!(binding.uses.len(), 2);
            let MonoCatNode::CatCurry { func: owner, .. } =
                module.graph.nodes[binding.construction]
            else {
                panic!("generated let helper");
            };
            let (use_ordinal, arm) = gw1_locus(&typed, owner, &binding.uses);
            let baseline = run_gw1(typed.clone(), Mutation::None);
            assert!(baseline.trace.borrow().frozen_inputs_derived);
            assert!(
                matches!(baseline.result, PrivateI2paPrepareResultV1::Prepared(_)),
                "the unmutated owning fixture prepares, as in C3T W1"
            );
            let reduced = GW1_WEIGHT.checked_sub(1).expect("weight one");
            for catalogue in [false, true] {
                let run = run_gw1(
                    typed.clone(),
                    Mutation::RetainedWeight {
                        catalogue,
                        owner: owner.index(),
                        from: GW1_WEIGHT,
                        to: reduced,
                    },
                );
                let (error, trace) = rejected_owner(run);
                // The complete diagnostic, at the independently located use.
                let (field, arm) = if catalogue {
                    (WeightField::UseOrigins, None)
                } else {
                    (WeightField::ArmOrigins, Some(arm))
                };
                assert_eq!(
                    error,
                    I2paErrorV1::B12WeightViolation {
                        field,
                        owner: Some(owner),
                        ordinary: true,
                        use_ordinal: Some(use_ordinal),
                        arm,
                        expected: reduced,
                        actual: GW1_WEIGHT,
                    }
                );
                assert_refused_at_post_a(&trace);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn c4_slice2_late_comparison_resource_refusal_restores_source_and_retains_prefix() {
    let worker = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            // R-W2: D2, no direct, three Potential uses with one helper each,
            // two constructions, three offsets and one distinct H entry.
            let work = 128
                + 22
                + 18 * 2
                + 2 * (3 * 3 * (16 * 4 + 16))
                + 64 * 3
                + 2 * 3
                + 16 * 2
                + 3
                + 1
                + 32;
            assert_eq!(work, 1892);
            let exact = run_rw2(Mutation::C4ComparisonLimit {
                expected: work,
                limit: work,
            });
            let exact_trace = exact.trace.borrow().clone();
            assert!(
                exact_trace.computed.is_some()
                    && exact_trace.checked
                    && exact_trace.protected_entered
            );
            let prefix = exact_trace.comparison[0].unwrap();
            assert_eq!(
                exact_trace.comparison[1].unwrap().reconstruction_work - prefix.reconstruction_work,
                work
            );
            assert_eq!(exact_trace.comparison_after_failure_attempts, 0);
            let short = run_rw2(Mutation::C4ComparisonLimit {
                expected: work,
                limit: work - 1,
            });
            let short_trace = short.trace.borrow().clone();
            assert_eq!(short_trace.comparison[0], Some(prefix));
            assert!(short_trace.comparison[1].is_none());
            assert!(short_trace.computed.is_some());
            assert!(!short_trace.checked && !short_trace.protected_entered);
            assert!(short_trace.authorizer_operand.is_none());
            assert!(!short_trace.frozen_inputs_derived && !short_trace.prospective_derived);
            assert_eq!(short_trace.comparison_after_failure_attempts, 0);
            let counters = short.terminal.borrow().unwrap();
            assert_eq!(counters.reconstruction_work, prefix.reconstruction_work);
            assert_eq!(counters.aggregate_work, prefix.aggregate_work);
            let PrivateI2paPrepareResultV1::Rejected(failure) = &short.result else {
                panic!("late refusal");
            };
            let recovered = failure.source.clone();
            let (error, _) = rejected_owner(short);
            assert!(matches!(
                error,
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "I2-P-A reconstruction work",
                    ..
                }
            ));
            let ordinals = rw2_ordinals(recovered.module());
            let mut retry = PrivateI2paConstructionSessionV1::fixture(
                recovered,
                ordinals.into_iter().collect(),
                I2paLimitsV1::default(),
                None,
            );
            let options = Options::default();
            let trace = options.trace.clone();
            retry.reservation = Some(options);
            let _result = retry.prepare();
            assert!(
                trace.borrow().checked && trace.borrow().frozen_inputs_derived,
                "recovered owner remains usable; later support result is separate"
            );
        })
        .unwrap();
    if let Err(payload) = worker.join() {
        std::panic::resume_unwind(payload);
    }
}
