//! C4 Slice 3 R1 two-build harness and shared raw fixtures (card 0014).
//!
//! NOT RUN at delivery. This file compiles unchanged in the integrated
//! Slice 2 tree (bbd5ec4) and in the R1 tree; in both it is mounted from
//! i2p_complete_reservation.rs. Codex A runs its two dump tests in each tree
//! and compares their stdout:
//! - `c4s3_r1_two_build_b1_counter_dump` prints P's six observer counters
//!   per subject (S3-B1 before and after values, B-S3-2);
//! - `c4s3_r1_two_build_native_product_dump` prints every native I1, A, B
//!   and C product with its root and readiness (S3-I1 predecessor
//!   equivalence, C-S3-5).
//! Neither asserts the values it prints; the comparison is between the two
//! runs. The raw fixtures (class R) are defined here so that both trees build
//! them from the same source shape; the R1 controls reuse them.

use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5 as h5;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use crate::compiler::semantic_signature;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use cranelift_entity::EntityRef;
use smallvec::smallvec;
use std::sync::atomic::{AtomicU64, Ordering};

// ---------------------------------------------------------------------------
// Raw fixtures (class R)
// ---------------------------------------------------------------------------

pub(super) fn node_of(module: &mut MonoCatModule, value: MonoCatNode) -> MonoCatId {
    module.graph.add_node(value, SourceAnchor::Unknown)
}

pub(super) fn define(
    module: &mut MonoCatModule,
    root: MonoCatId,
    name: &str,
    kind: DefinitionKind,
) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Unknown,
    })
}

/// i2p_c4_slice2_tests.rs `annotate`: every definition declares one scalar
/// protocol with a scalar output, and each listed node produces a callable of
/// that protocol.
pub(super) fn annotate_scalar(
    module: &mut MonoCatModule,
    callable_nodes: &[MonoCatId],
) -> CallableEntrySignatureId {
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
    protocol
}

/// One direct CurrentClosure call, `Eval(Current, [Identity])`.
fn current_call(module: &mut MonoCatModule) -> (MonoCatId, MonoCatId) {
    let current = node_of(module, MonoCatNode::CatCurrentClosure);
    let argument = node_of(module, MonoCatNode::CatIdentity);
    let call = node_of(
        module,
        MonoCatNode::CatEval {
            closure: current,
            arguments: smallvec![argument],
        },
    );
    module.graph.application_argument_counts[call] = Some(1);
    (current, call)
}

/// Every definition, 0-based, in definition order (the R-W2 convention of
/// i2p_c4_owning_tests.rs).
pub(super) fn all_ordinals(module: &MonoCatModule) -> Vec<(DefId, u32)> {
    module
        .definitions
        .keys()
        .enumerate()
        .map(|(ordinal, definition)| (definition, u32::try_from(ordinal).expect("ordinal")))
        .collect()
}

/// Every non-Closure definition, 1-based (the CC1 fixture convention).
pub(super) fn source_ordinals(module: &MonoCatModule) -> Vec<(DefId, u32)> {
    module
        .definitions
        .iter()
        .filter(|(_, data)| data.kind != DefinitionKind::Closure)
        .enumerate()
        .map(|(ordinal, (definition, _))| {
            (definition, u32::try_from(ordinal + 1).expect("ordinal"))
        })
        .collect()
}

/// N5 (R0 corpus): one CurrentClosure node reached by two paths in a Fix
/// helper. The helper's root is a Fanout of one direct CurrentClosure call at
/// both [0] and [1], so the Current node occurs at [0, 0] and [1, 0]; the
/// owner's root is a Fix of the helper. Shape and signatures follow
/// i2p_c4_slice2_tests.rs `current_shared(false)` without its non-helper
/// owner, except that the owner returns the helper's callable: P's typed
/// fixture boundary (`semantic_signature::validate_existing`) checks a
/// definition's root output against its declared output, which that
/// fixture, built for acquisition alone, never crosses. Every raw fixture
/// here publishes V4 only if the bootstrap accepts it; a refusal is that
/// subject's first refusal, recorded by its user, and never repaired here.
pub(super) struct N5 {
    pub(super) module: MonoCatModule,
    pub(super) helper: DefId,
    pub(super) owner: DefId,
    /// The shared direct call, the parent of both Current occurrences.
    pub(super) call: MonoCatId,
}

pub(super) fn n5() -> N5 {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let (current, call) = current_call(&mut module);
    let root = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: call,
            right: call,
        },
    );
    let helper = define(&mut module, root, "n5.helper", DefinitionKind::Closure);
    let fix = node_of(&mut module, MonoCatNode::CatFix { func: helper });
    let owner = define(&mut module, fix, "n5.owner", DefinitionKind::Function);
    annotate_scalar(&mut module, &[current, fix]);
    let scalar = module.callable_signatures.outputs_by_definition[owner].expect("scalar output");
    let callable = module.node_semantic_signatures[fix]
        .as_ref()
        .expect("the Fix produces the helper's callable")
        .target;
    let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: callable,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[owner] = Some(owner_protocol);
    module.callable_signatures.outputs_by_definition[owner] = Some(callable);
    module.callable_topology = build_topology(&module).ok();
    N5 {
        module,
        helper,
        owner,
        call,
    }
}

/// N14 (R2 section 4.1): three Fix helpers h0, h1, h2 whose produced
/// identities differ in length, because their Fix sites lie at paths of
/// lengths 1, 2 and 3 in the one owner, whose root is
/// Fanout{Fix h0, Fanout{Fix h1, Fanout{Fix h2, Unit}}}. h0 holds no
/// CurrentClosure (k = 0); h1 is N5's shape, one Current node at [0, 0] and
/// [1, 0] (k = 1); h2 is Fanout{call, Fanout{call, call}} over three distinct
/// Current nodes at [0, 0], [1, 0, 0] and [1, 1, 0] (k = 3).
pub(super) struct N14 {
    pub(super) module: MonoCatModule,
    pub(super) helpers: [DefId; 3],
    pub(super) owner: DefId,
}

pub(super) fn n14() -> N14 {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let h0_root = node_of(&mut module, MonoCatNode::CatIdentity);
    let (shared, shared_call) = current_call(&mut module);
    let h1_root = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: shared_call,
            right: shared_call,
        },
    );
    let (c0, call0) = current_call(&mut module);
    let (c1, call1) = current_call(&mut module);
    let (c2, call2) = current_call(&mut module);
    let inner = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: call1,
            right: call2,
        },
    );
    let h2_root = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: call0,
            right: inner,
        },
    );
    let h0 = define(&mut module, h0_root, "n14.h0", DefinitionKind::Closure);
    let h1 = define(&mut module, h1_root, "n14.h1", DefinitionKind::Closure);
    let h2 = define(&mut module, h2_root, "n14.h2", DefinitionKind::Closure);
    let fix0 = node_of(&mut module, MonoCatNode::CatFix { func: h0 });
    let fix1 = node_of(&mut module, MonoCatNode::CatFix { func: h1 });
    let fix2 = node_of(&mut module, MonoCatNode::CatFix { func: h2 });
    let unit = node_of(&mut module, MonoCatNode::CatUnit);
    let level2 = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: fix2,
            right: unit,
        },
    );
    let level1 = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: fix1,
            right: level2,
        },
    );
    let root = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: fix0,
            right: level1,
        },
    );
    let owner = define(&mut module, root, "n14.owner", DefinitionKind::Function);
    annotate_scalar(&mut module, &[shared, c0, c1, c2, fix0, fix1, fix2]);
    // R2 section 4.1: a bootstrap refusal of the k = 0 helper is recorded by
    // the controls (their first refusal), never repaired here.
    module.callable_topology = build_topology(&module).ok();
    N14 {
        module,
        helpers: [h0, h1, h2],
        owner,
    }
}

/// N15 (R2 section 4.1): two noncurrent constructions whose protocols'
/// semantic identities differ in length: c1, one capture-free Curry node of
/// the Closure h1 reached by two paths ([0, 0] and [0, 1]); c2, one static
/// reference to the Function h2 at [1]. h1's protocol takes a pair, h2's a
/// scalar.
pub(super) fn n15() -> (MonoCatModule, DefId) {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let h1_root = node_of(&mut module, MonoCatNode::CatIdentity);
    let h2_root = node_of(&mut module, MonoCatNode::CatIdentity);
    let curry = node_of(
        &mut module,
        MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![],
        },
    );
    let pair = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: curry,
            right: curry,
        },
    );
    let reference = node_of(&mut module, MonoCatNode::CatConstant("n15.h2".into()));
    let root = node_of(
        &mut module,
        MonoCatNode::CatFanout {
            left: pair,
            right: reference,
        },
    );
    let h1 = define(&mut module, h1_root, "n15.h1", DefinitionKind::Closure);
    let h2 = define(&mut module, h2_root, "n15.h2", DefinitionKind::Function);
    let owner = define(&mut module, root, "n15.owner", DefinitionKind::Function);
    assert_eq!(h1, DefId::new(0));
    let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![scalar, scalar]));
    let long = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair_object,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    let short = module.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    let long_callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(long));
    let short_callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(short));
    for (definition, protocol) in [(h1, long), (h2, short), (owner, short)] {
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(scalar);
    }
    module.static_definition_targets[reference] = Some(h2);
    module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
        source: scalar,
        target: long_callable,
    });
    module.node_semantic_signatures[reference] = Some(SemanticMorphismSignature {
        source: scalar,
        target: short_callable,
    });
    module.callable_topology = build_topology(&module).ok();
    (module, owner)
}

/// CA (R): one ordinary use whose closure is a capture-free Curry of a
/// Closure helper, `Eval(Curry(h, []), [Snd])`. A construction at the closure
/// is its only declared protocol source: raw (no transport) and no node
/// signature on the Curry, so A-3a decides by its construction branch (R1
/// P0-4, "construction alone"). The helper follows R-W2's closure convention.
/// `mismatch` adds the one differing fact: the Curry's node signature
/// declares a second, distinct protocol. V4 is published only if it accepts.
/// The mismatch twin never crosses P's typed fixture boundary, which checks
/// a Curry's declared callable against its helper's protocol; it is for
/// native use only.
pub(super) fn ca(mismatch: bool) -> (MonoCatModule, DefId, DefId, MonoCatId) {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let helper_root = node_of(&mut module, MonoCatNode::CatIdentity);
    let curry = node_of(
        &mut module,
        MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![],
        },
    );
    let argument = node_of(&mut module, MonoCatNode::CatSnd);
    let eval = node_of(
        &mut module,
        MonoCatNode::CatEval {
            closure: curry,
            arguments: smallvec![argument],
        },
    );
    module.graph.application_argument_counts[eval] = Some(1);
    let helper = define(
        &mut module,
        helper_root,
        "ca.helper",
        DefinitionKind::Closure,
    );
    let owner = define(&mut module, eval, "ca.owner", DefinitionKind::Function);
    assert_eq!(helper, DefId::new(0));
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let environment = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![i64_object]));
    let helper_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![environment, i64_object]));
    let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: helper_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    let owner_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![i64_object, i64_object]));
    let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: owner_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[helper] = Some(helper_protocol);
    module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
    module.callable_signatures.by_definition[owner] = Some(owner_protocol);
    module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
    module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
        source: owner_domain,
        target: i64_object,
    });
    if mismatch {
        let flag = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let other = module.callable_signatures.declare(CallableEntrySignature {
            domain: flag,
            codomain: flag,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        let other_callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(other));
        module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
            source: owner_domain,
            target: other_callable,
        });
    }
    module.callable_topology = build_topology(&module).ok();
    (module, owner, helper, curry)
}

// ---------------------------------------------------------------------------
// Genuine texts (class G)
// ---------------------------------------------------------------------------

/// C3 genuine weighting subjects (c3_weighting_textual_tests.rs W1, W5_TAIL).
pub(super) const W1: &str = "fn{main, {}, let{q, recur{10}, add{q{2}, q{3}}}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
pub(super) const W5_TAIL: &str =
    "fn{main, {}, recur{10, 2}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";
/// The fixed corpus texts of i2p_source_eligibility.rs (forward_call.loom and
/// make_adder.loom), byte for byte.
pub(super) const FC: &str =
    "fn{main, {x},\n    forward_target{x, 2}}\n\nfn{forward_target, {a, b},\n    add{a, b}}\n";
pub(super) const MA: &str = "fn{main, {x, y}, apply{make_adder{x}, y}}\nfn{apply, {f, arg}, f{arg}}\nfn{make_adder, {x}, fn{inner, {y}, add{x, y}}}\n";

/// The finite text acquisition of i2p_c4_owning_tests.rs `acquire_text`.
pub(super) fn acquire_text(text: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = NEXT
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .expect("temporary-directory counter exhausted");
    let dir = std::env::temp_dir().join(format!("loom_c4s3_r1_text_{}_{}", std::process::id(), id));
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

/// Runs `body` on a thread with the 64 MiB stack the G-W1 owning control uses.
pub(super) fn with_stack(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(body)
        .unwrap()
        .join()
        .unwrap();
}

// ---------------------------------------------------------------------------
// The two dumps
// ---------------------------------------------------------------------------

struct RawSubject {
    name: &'static str,
    module: MonoCatModule,
    ordinals: Vec<(DefId, u32)>,
}

/// The raw corpus, each with the ordinals its existing P controls use.
fn raw_subjects() -> Vec<RawSubject> {
    let (rw2, _) = h5::tests::occurrence_origin_fixture(0);
    let rw2_ordinals = all_ordinals(&rw2);
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let (rc, rc_owner, _) = h5::tests::recursive_current_origin_fixture();
    let (st, st_owner, st_helper) = h5::tests::static_reference_origin_fixture();
    let (n11, n11_owner) = h5::tests::curry_fixture(false, 2);
    let n5 = n5();
    let n5_ordinals = source_ordinals(&n5.module);
    let n14 = n14();
    let n14_ordinals = source_ordinals(&n14.module);
    let (n15, _) = n15();
    let n15_ordinals = source_ordinals(&n15);
    let (ca, ca_owner, _, _) = ca(false);
    vec![
        RawSubject {
            name: "R-W2",
            module: rw2,
            ordinals: rw2_ordinals,
        },
        RawSubject {
            name: "OOI",
            module: ooi,
            ordinals: vec![(ooi_owner, 1)],
        },
        RawSubject {
            name: "RC",
            module: rc,
            ordinals: vec![(rc_owner, 1)],
        },
        RawSubject {
            name: "ST",
            module: st,
            ordinals: vec![(st_owner, 1), (st_helper, 2)],
        },
        RawSubject {
            name: "N11",
            module: n11,
            ordinals: vec![(n11_owner, 1)],
        },
        RawSubject {
            name: "N5",
            module: n5.module,
            ordinals: n5_ordinals,
        },
        RawSubject {
            name: "N14",
            module: n14.module,
            ordinals: n14_ordinals,
        },
        RawSubject {
            name: "N15",
            module: n15,
            ordinals: n15_ordinals,
        },
        RawSubject {
            name: "CA",
            module: ca,
            ordinals: vec![(ca_owner, 1)],
        },
    ]
}

fn counter_line(counters: Option<I2paReadinessCountersV1>) -> String {
    match counters {
        Some(c) => format!(
            "six=[{}, {}, {}, {}, {}, {}] full={c:?}",
            c.source_records,
            c.source_canonical_bytes,
            c.canonical_output_bytes,
            c.canonical_ordering_work,
            c.reconstruction_work,
            c.aggregate_work
        ),
        None => "six=none".to_string(),
    }
}

fn outcome_line(result: PrivateI2paPrepareResultV1) -> String {
    match result {
        PrivateI2paPrepareResultV1::Prepared(_) => "prepared".to_string(),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            format!(
                "rejected stage={:?} error={:?}",
                failure.stage, failure.error
            )
        }
    }
}

/// S3-B1 values: one P preparation per subject with default limits and the
/// default options; the six counters are source records, source canonical
/// bytes, canonical output bytes, canonical ordering work, reconstruction
/// work and aggregate work, from the terminal meter snapshot.
#[test]
fn c4s3_r1_two_build_b1_counter_dump() {
    for subject in raw_subjects() {
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            typed_preserving_original(subject.module),
            subject.ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        let terminal = Rc::new(RefCell::new(None));
        session.terminal = Some(Rc::clone(&terminal));
        session.reservation = Some(Options::default());
        let outcome = outcome_line(session.prepare());
        let counters = *terminal.borrow();
        println!(
            "C4S3_B1 subject={} outcome={outcome} {}",
            subject.name,
            counter_line(counters)
        );
    }
    with_stack(|| {
        for (name, text) in [("W1", W1), ("W5_TAIL", W5_TAIL), ("FC", FC), ("MA", MA)] {
            let typed = acquire_text(text);
            let mut session = PrivateI2paConstructionSessionV1::entry(typed);
            session.derivation_profile = session.derivation_profile.with_invocation_v2();
            session.limits.source_canonical_bytes = 1_073_741_824;
            session.limits.canonical_output_bytes = 1_073_741_824;
            session.limits.canonical_ordering_work = 1_073_741_824;
            session.limits.reconstruction_work = 1_073_741_824;
            session.limits.aggregate_work = 4_294_967_296;
            let terminal = Rc::new(RefCell::new(None));
            session.terminal = Some(Rc::clone(&terminal));
            session.reservation = Some(Options {
                profile: session.derivation_profile.clone(),
                ..Options::default()
            });
            let outcome = outcome_line(session.prepare());
            let counters = *terminal.borrow();
            println!(
                "C4S3_B1 subject={name} outcome={outcome} {}",
                counter_line(counters)
            );
        }
    });
}

/// Every native product of one subject, in P's stage order, forward and
/// reverse I1, with the bootstrap published (both trees' A entrances read it).
fn dump_products(
    name: &str,
    module: &MonoCatModule,
    sources: &h5::SourceOwnerAuthoritySetV1,
    mode: EntryDerivationModeV1,
    compatibility: h5::i2b_candidate_protocol_meet::InvocationCompatibilityRule,
) {
    let off = AuthorityObservationV1::disabled();
    let forward = h5::derive_shadow_with_order_selected_observed(
        module,
        sources,
        h5::I1Limits::default(),
        h5::TraversalOrder::Forward,
        mode,
        &off,
    );
    println!("C4S3_PRODUCTS subject={name} stage=I1F value={forward:?}");
    let reverse = h5::derive_shadow_with_order_selected_observed(
        module,
        sources,
        h5::I1Limits::default(),
        h5::TraversalOrder::Reverse,
        mode,
        &off,
    );
    println!("C4S3_PRODUCTS subject={name} stage=I1R value={reverse:?}");
    let Ok(shadow) = forward else {
        return;
    };
    let traversal = h5::i2b_candidate_origin::derive_origin_replay(module, &shadow);
    println!("C4S3_PRODUCTS subject={name} stage=AT value={traversal:?}");
    let ordinary = h5::i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow);
    println!("C4S3_PRODUCTS subject={name} stage=AO value={ordinary:?}");
    let (Ok(traversal), Ok(ordinary)) = (traversal, ordinary) else {
        return;
    };
    let subjects = h5::i2b_subject_requirement::derive_subject_requirements_selected_observed(
        module, &shadow, &traversal, &ordinary, mode, &off,
    );
    println!("C4S3_PRODUCTS subject={name} stage=B value={subjects:?}");
    let Ok(subjects) = subjects else {
        return;
    };
    let meets = h5::i2b_candidate_protocol_meet::derive_candidate_protocol_meets_selected_observed(
        module,
        &shadow,
        &traversal,
        &ordinary,
        &subjects,
        mode,
        compatibility,
        &off,
    );
    println!("C4S3_PRODUCTS subject={name} stage=C value={meets:?}");
    // R2: invoke C's actual native producer with terminal consultation off.
    // The bootstrap states are separate owned modules. Mode and rule come
    // from this exact request, including EntryV1/V2 when selected by ID.
    let mut without_bootstrap = module.clone();
    without_bootstrap.callable_topology = None;
    for (state, input) in [("PRESENT", module), ("NONE", &without_bootstrap)] {
        for (direction, order) in [
            ("FORWARD", h5::TraversalOrder::Forward),
            ("REVERSE", h5::TraversalOrder::Reverse),
        ] {
            let native = h5::i2b_candidate_protocol_meet::derive_with_order_selected_observed(
                input,
                &shadow,
                &traversal,
                &ordinary,
                &subjects,
                h5::i2b_candidate_protocol_meet::I2bCandidateMeetLimits::default(),
                order,
                false,
                mode,
                compatibility,
                &off,
            );
            assert_eq!(native, meets, "{name}: native C {state}/{direction}");
            if let Ok(value) = &native {
                h5::i2b_candidate_protocol_meet::independently_reconstruct_native_candidate_protocol_meets_selected_observed(
                    input, &shadow, &traversal, &ordinary, &subjects,
                    value, mode, compatibility, &off,
                ).unwrap_or_else(|error| panic!("{name}: C reverse validation {state}/{direction}: {error:?}"));
            }
            println!(
                "C4S3_R2_NATIVE_C subject={name} bootstrap={state} order={direction} value={native:?}"
            );
        }
    }
}

/// S3-I1 predecessor equivalence: the native I1, A, B and C products, roots
/// and readiness on the raw corpus (Baseline, fixture authority) and on the
/// genuine corpus (EntryV1, production authority).
#[test]
fn c4s3_r1_two_build_native_product_dump() {
    for subject in raw_subjects() {
        let sources = h5::tests::sources(&subject.module, &subject.ordinals);
        dump_products(
            subject.name,
            &subject.module,
            &sources,
            EntryDerivationModeV1::Baseline,
            h5::i2b_candidate_protocol_meet::InvocationCompatibilityRule::V1,
        );
    }
    with_stack(|| {
        for (name, text) in [("W1", W1), ("W5_TAIL", W5_TAIL), ("FC", FC), ("MA", MA)] {
            let typed = acquire_text(text);
            let mut module = typed.module().clone();
            module.callable_topology = build_topology(&module).ok();
            let sources = h5::SourceOwnerAuthoritySetV1::production(&module).unwrap();
            dump_products(
                name,
                &module,
                &sources,
                EntryDerivationModeV1::EntryV1,
                h5::i2b_candidate_protocol_meet::InvocationCompatibilityRule::V1,
            );
        }
    });
}

/// A's bounded C-S3-5 extension: retain the actual paired-input fixture
/// authority and compatibility. This never installs or removes EA claims.
pub(super) fn dump_id_products(
    name: &str,
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    entry_v1: bool,
    invocation_v2: bool,
) {
    let mut published = module.clone();
    match build_topology(&published) {
        Ok(topology) => published.callable_topology = Some(topology),
        Err(error) => {
            println!("C4S3_PRODUCTS subject=ID_{name} stage=bootstrap value={error:?}");
            return;
        }
    }
    let sources = h5::tests::sources(&published, ordinals);
    dump_products(
        &format!("ID_{name}"),
        &published,
        &sources,
        if entry_v1 {
            EntryDerivationModeV1::EntryV1
        } else {
            EntryDerivationModeV1::Baseline
        },
        if invocation_v2 {
            h5::i2b_candidate_protocol_meet::InvocationCompatibilityRule::V2
        } else {
            h5::i2b_candidate_protocol_meet::InvocationCompatibilityRule::V1
        },
    );
}
