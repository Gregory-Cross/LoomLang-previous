//! C4 Slice 3 R1 review-finding controls (card 0014). NOT RUN at delivery.
//!
//! Each control answers one finding of Codex C's C0053 review (C-S3-1 to
//! C-S3-5) or of Codex B's account review (B-S3-1 to B-S3-3); the R1
//! disposition table maps them by name. Subjects are raw (class R) unless
//! named genuine (class G). Operands are enumerated here from source shape
//! and the R1/R2 account, before any producer output; byte operands come
//! from the before run's shadow (R2 section 4.3). A window control bounds one
//! named request with a real resource limit: the exact allowance admits it,
//! one short refuses it there, and the debits are unchanged. Where a control
//! cannot be in that form, its comment says why.

use super::super::c4_slice3_two_build as fixtures;
use super::*;
use crate::compiler::callable_materialization::CallableMaterializationError;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{
    AuthorityObservationFailureV1, AuthorityWorkV1,
};
use crate::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
use crate::pcg::callable_topology::{CaptureModeRequirement, CaptureSource, LogicalCapturePath};
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};
use crate::pcg::module::MonoCatDefinition;
use std::collections::{BTreeMap, BTreeSet};

#[path = "r2.rs"]
mod r2;

pub(in super::super) fn explicit_bound_r2_sheet(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    entry_v1: bool,
) {
    r2::explicit_bound_sheet(module, ordinals, entry_v1);
}

// ---------------------------------------------------------------------------
// Bounded windows, owning checks and subjects
// ---------------------------------------------------------------------------

/// A native observer's log with one real window: inside the `occurrence`-th
/// (0-based) entry to the named boundary, requests of one work kind are
/// bounded, cumulatively, by the limit. Every admitted request and every
/// boundary mark is logged; the first refusal sticks.
#[derive(Debug, Default)]
struct Window {
    debits: Vec<(AuthorityWorkV1, usize)>,
    marks: Vec<(&'static str, bool)>,
    denied: Option<(AuthorityWorkV1, usize)>,
    /// How many requests were admitted when the window opened.
    at_entry: Option<usize>,
    open: bool,
    exited: bool,
    spent: usize,
    entries: usize,
}

fn window_observer(
    name: &'static str,
    occurrence: usize,
    work: AuthorityWorkV1,
    limit: usize,
) -> (AuthorityObservationV1, Rc<RefCell<Window>>) {
    let state = Rc::new(RefCell::new(Window::default()));
    let charging = Rc::clone(&state);
    let marking = Rc::clone(&state);
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        let mut w = charging.borrow_mut();
        if w.open && kind == work {
            if w.spent + amount > limit {
                w.denied = Some((kind, amount));
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "C4-S3 R1 boundary window",
                    limit,
                });
            }
            w.spent += amount;
        }
        w.debits.push((kind, amount));
        Ok(())
    })
    .with_operation_boundary(move |label, after| {
        let mut w = marking.borrow_mut();
        w.marks.push((label, after));
        if label != name {
            return;
        }
        if !after {
            if w.entries == occurrence {
                let admitted = w.debits.len();
                w.open = true;
                w.at_entry = Some(admitted);
            }
            w.entries += 1;
        } else if w.open {
            w.open = false;
            w.exited = true;
        }
    });
    (observer, state)
}

/// A logging observer with no window (no boundary is named "").
fn logging_observer() -> (AuthorityObservationV1, Rc<RefCell<Window>>) {
    window_observer("", 0, AuthorityWorkV1::Operation, 0)
}

fn window_label(resource: C4WindowResource) -> &'static str {
    match resource {
        C4WindowResource::ReconstructionWork => "I2-P-A reconstruction work",
        C4WindowResource::SourceCanonicalBytes => "I2-P-A source canonical bytes",
        C4WindowResource::CanonicalOutputBytes => "I2-P-A canonical output bytes",
    }
}

fn window_spent(counters: &I2paReadinessCountersV1, resource: C4WindowResource) -> usize {
    match resource {
        C4WindowResource::ReconstructionWork => counters.reconstruction_work,
        C4WindowResource::SourceCanonicalBytes => counters.source_canonical_bytes,
        C4WindowResource::CanonicalOutputBytes => counters.canonical_output_bytes,
    }
}

fn outcome(owned: &Owned) -> String {
    match &owned.result {
        PrivateI2paPrepareResultV1::Prepared(_) => "prepared".to_string(),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            format!("rejected {:?} {:?}", failure.stage, failure.error)
        }
    }
}

/// The owning half of one exact/one-short control.
struct Bounded {
    /// The bounded coordinate's spent value at the window's entry, equal in
    /// both runs: the same earlier prefix was admitted.
    start: usize,
    exact: Owned,
    short_runs: (usize, usize),
    short_events: Vec<hooks::Event>,
}

/// Exact and one short at the `occurrence`-th entry to `name` on the real P
/// owner, against an untampered run of the same subject. Exact leaves the
/// window having spent exactly `expected` (P asserts it at the window's
/// exit) and ends as the untampered run does, with the same effects. One
/// short is refused there with the bounded resource's own label and the
/// limit start + expected - 1; its effects are a prefix of the exact run's;
/// the owner is restored and the prefix kept (`rejected`); and the bounded
/// coordinate spends nothing more.
fn owning_window(
    run: &dyn Fn(Mutation) -> Owned,
    name: &'static str,
    occurrence: usize,
    resource: C4WindowResource,
    expected: usize,
) -> Bounded {
    assert!(expected > 0, "{name}: a window prices a nonzero request");
    let bounded = |limit| Mutation::C4BoundaryLimit {
        name,
        occurrence,
        resource,
        expected,
        limit,
    };
    let baseline = run(Mutation::None);
    let exact = run(bounded(expected));
    let window = exact.trace.borrow().window;
    let Some((start, true)) = window else {
        panic!("{name} #{occurrence}: the exact window was not left: {window:?}");
    };
    assert_eq!(
        outcome(&exact),
        outcome(&baseline),
        "{name}: exact ends as untampered"
    );
    assert_eq!(
        (exact.runs, &exact.events),
        (baseline.runs, &baseline.events),
        "{name}: exact effects"
    );
    let short = run(bounded(expected - 1));
    let terminal = Rc::clone(&short.terminal);
    let short_events = short.events.clone();
    assert!(
        exact.events.starts_with(&short_events),
        "{name}: the refused run's effects are a prefix of the admitted run's"
    );
    let (error, trace, short_runs) = rejected(short);
    assert_eq!(
        trace.window,
        Some((start, false)),
        "{name}: the same prefix; the window is never left"
    );
    assert_eq!(
        error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: window_label(resource),
            limit: start + expected - 1,
        },
        "{name} #{occurrence}"
    );
    let counters = terminal.borrow().expect("terminal counters");
    assert_eq!(
        window_spent(&counters, resource),
        start,
        "{name}: nothing more is spent in the bounded coordinate"
    );
    Bounded {
        start,
        exact,
        short_runs,
        short_events,
    }
}

/// The owning route's fresh bootstrap refused first: before the meter
/// existed (no terminal counters), before any scanner run, with the owner
/// and its original topology restored.
fn bootstrap_refused(owned: Owned, expected: CallableMaterializationError) {
    let Owned {
        result,
        before,
        terminal,
        runs,
        events,
        ..
    } = owned;
    let PrivateI2paPrepareResultV1::Rejected(failure) = result else {
        panic!("a refused bootstrap was admitted");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::CallableMaterialization(expected)
    );
    assert!(failure.blocked.is_none());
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
    );
    assert!(
        terminal.borrow().is_none(),
        "refused before any metered work"
    );
    assert_eq!(runs, (0, 0));
    assert!(events.is_empty());
}

fn rw2_run(mutation: Mutation) -> Owned {
    let (module, _) = h5::tests::occurrence_origin_fixture(0);
    let ordinals = ordinals_of(&module);
    prepare_owned(module, ordinals, mutation, None)
}

fn n11_run(mutation: Mutation) -> Owned {
    let (module, owner) = h5::tests::curry_fixture(false, 2);
    prepare_owned(module, vec![(owner, 1)], mutation, None)
}

fn rc_run(mutation: Mutation) -> Owned {
    let (module, owner, _) = h5::tests::recursive_current_origin_fixture();
    prepare_owned(module, vec![(owner, 1)], mutation, None)
}

fn ooi_run(mutation: Mutation) -> Owned {
    let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    prepare_owned(module, vec![(owner, 1)], mutation, None)
}

fn ca_run(mutation: Mutation) -> Owned {
    let (module, owner, _, _) = fixtures::ca(false);
    prepare_owned(module, vec![(owner, 1)], mutation, None)
}

/// G-W1 through the real P owner with the existing owning fixture's settings
/// (i2p_c4_owning_tests.rs `run_gw1`: entry profile, invocation v2, raised
/// limits), recording the scanner taps.
fn w1_run(mutation: Mutation) -> Owned {
    text_run(fixtures::W1, mutation)
}

fn text_run(text: &str, mutation: Mutation) -> Owned {
    let typed = fixtures::acquire_text(text);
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
    let _guard = hook(None);
    hooks::record();
    let result = session.prepare();
    let runs = (hooks::runs(), hooks::checked_runs());
    let events = hooks::events();
    let windows = hooks::windows();
    Owned {
        result,
        before,
        trace,
        terminal,
        runs,
        events,
        windows,
    }
}

fn references(events: &[hooks::Event]) -> Vec<(DefId, Vec<u16>)> {
    events
        .iter()
        .filter_map(|event| match event {
            hooks::Event::Reference { helper, path } => Some((*helper, path.clone())),
            _ => None,
        })
        .collect()
}

/// Helpers with recursive authority, from source: every definition named by
/// a Fix, or by a Curry whose site is recursive, anywhere.
fn recursive_helpers(module: &MonoCatModule) -> BTreeSet<DefId> {
    occurrences(module)
        .into_iter()
        .filter_map(|(_, _, value)| match &module.graph.nodes[value] {
            MonoCatNode::CatFix { func } => Some(*func),
            MonoCatNode::CatCurry { func, .. }
                if module
                    .recursive_callable_sites
                    .get(value)
                    .copied()
                    .unwrap_or(false) =>
            {
                Some(*func)
            }
            _ => None,
        })
        .collect()
}

/// The origins B inherits for one helper: its Fix and recursive-Curry
/// construction occurrences.
fn recursive_origins(module: &MonoCatModule, helper: DefId) -> usize {
    occurrences(module)
        .into_iter()
        .filter(|(_, _, value)| match &module.graph.nodes[*value] {
            MonoCatNode::CatFix { func } => *func == helper,
            MonoCatNode::CatCurry { func, .. } => {
                *func == helper
                    && module
                        .recursive_callable_sites
                        .get(*value)
                        .copied()
                        .unwrap_or(false)
            }
            _ => false,
        })
        .count()
}

/// One helper's CurrentClosure occurrences, by path, in the scanner's order:
/// preorder with increasing child ordinals forward, decreasing in reverse.
fn current_paths(module: &MonoCatModule, helper: DefId, reverse: bool) -> Vec<Vec<u16>> {
    fn walk(
        module: &MonoCatModule,
        value: MonoCatId,
        path: &mut Vec<u16>,
        reverse: bool,
        out: &mut Vec<Vec<u16>>,
    ) {
        if matches!(module.graph.nodes[value], MonoCatNode::CatCurrentClosure) {
            out.push(path.clone());
        }
        let mut kids = Vec::new();
        module.graph.nodes[value].visit_children(|child| kids.push(child));
        let mut ordinals: Vec<usize> = (0..kids.len()).collect();
        if reverse {
            ordinals.reverse();
        }
        for ordinal in ordinals {
            path.push(u16::try_from(ordinal).expect("fixture ordinal"));
            walk(module, kids[ordinal], path, reverse, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    walk(
        module,
        module.definitions[helper].root,
        &mut Vec::new(),
        reverse,
        &mut out,
    );
    out
}

/// The reference sheet of B over its helpers in the given order.
fn reference_sheet(
    module: &MonoCatModule,
    helpers: &[DefId],
    reverse: bool,
) -> Vec<(DefId, Vec<u16>)> {
    helpers
        .iter()
        .flat_map(|helper| {
            current_paths(module, *helper, reverse)
                .into_iter()
                .map(move |path| (*helper, path))
        })
        .collect()
}

fn window_at(owned: &Owned, run: usize) -> (usize, usize) {
    owned.windows.get(run).copied().unwrap_or((0, 0))
}

/// A raw fixture publishes V4 only if the bootstrap accepts it. A refusal is
/// the subject's first refusal: recorded by this message, never repaired.
fn assert_bootstrap(name: &str, module: &MonoCatModule) {
    assert!(
        module.callable_topology.is_some(),
        "{name}: the bootstrap refused first: {:?}",
        build_topology(module).err()
    );
}

// ---------------------------------------------------------------------------
// C-S3-1 and C-S3-2: the repaired authorizations at the owning boundary
// ---------------------------------------------------------------------------

/// C-S3-1, owning. The first scanner predicate of the preparation is the
/// exhausted test at R-W2's helper root (DefId 0, a lone Identity, scanned
/// first) in I1 forward pass 1, checked run 0. Its admission, Operation 1,
/// is bounded at P's reconstruction-work coordinate. One short refuses before
/// the predicate runs: no predicate and no pop is tapped, run 0 is the only
/// run, and P reports the sticky resource failure with the owner restored
/// and the prefix kept. Exact admits it and ends as untampered.
#[test]
fn c4s3_r1_c_s3_1_owning_predicate_admission_precedes_the_exhausted_test() {
    let (module, _) = h5::tests::occurrence_origin_fixture(0);
    let first = module.definitions.keys().next().expect("a definition");
    assert_eq!(first, DefId::new(0));
    let root = module.definitions[first].root;
    assert!(matches!(module.graph.nodes[root], MonoCatNode::CatIdentity));
    let mut children = 0usize;
    module.graph.nodes[root].visit_children(|_| children += 1);
    assert_eq!(children, 0, "the first predicate finds its frame exhausted");
    let bounded = owning_window(
        &rw2_run,
        "c4 scan predicate",
        0,
        C4WindowResource::ReconstructionWork,
        1,
    );
    assert_eq!(bounded.short_runs, (1, 1));
    assert!(
        bounded.short_events.is_empty(),
        "no predicate and no pop: {:?}",
        bounded.short_events
    );
    assert_eq!(
        bounded.exact.events[..2],
        [
            hooks::Event::Predicate { run: Some(0) },
            hooks::Event::Pop { run: Some(0) },
        ]
    );
    println!("C4S3_R1_C_S3_1 start={}", bounded.start);
}

/// C-S3-2, owning. N11 (`curry_fixture(false, 2)`) has one Curry relation
/// whose two binders both have LocalLexicalBinder authorities, so
/// |capture_source_authorities| = 2. The first capture-binder request of the
/// preparation is that relation's binder 0 in I1 forward's capture
/// derivation, after both of I1 forward's scans: Operation 8 + 0 + 2 = 10.
/// One short refuses before the list exists (no CaptureList tap); exact
/// allocates the two-binder list.
#[test]
fn c4s3_r1_c_s3_2_owning_capture_list_waits_for_binder_zero() {
    let (module, owner) = h5::tests::curry_fixture(false, 2);
    let site = module.definitions[owner].root;
    let MonoCatNode::CatCurry { captures, .. } = &module.graph.nodes[site] else {
        panic!("N11's root is its Curry");
    };
    assert_eq!(captures.len(), 2);
    assert_eq!(module.capture_source_authorities.len(), 2);
    // Binder ordinal 0: 8 + 0 + |capture_source_authorities|.
    let amount = 8 + module.capture_source_authorities.len();
    let bounded = owning_window(
        &n11_run,
        "c4 capture binder",
        0,
        C4WindowResource::ReconstructionWork,
        amount,
    );
    assert_eq!(bounded.short_runs, (2, 2), "both I1 forward scans ran");
    assert!(
        !bounded
            .short_events
            .iter()
            .any(|event| matches!(event, hooks::Event::CaptureList { .. })),
        "no capture list before binder zero's admission"
    );
    assert!(
        bounded
            .exact
            .events
            .contains(&hooks::Event::CaptureList { binders: 2 })
    );
}

// ---------------------------------------------------------------------------
// C-S3-4: B's reference population and an actual omission
// ---------------------------------------------------------------------------

/// C-S3-4, sheet. B's CurrentClosure references, tapped at emission, equal
/// an independent (helper, path) sheet in both orders on N5 (one node at two
/// paths), N14 (k = 0, 1 and 3) and RC. The helper sequence is I1's
/// recursive_current order (forward) and its reverse; its population is the
/// source sheet's. Requirements are references times inherited origins, a
/// population distinct from the references.
#[test]
fn c4s3_r1_c_s3_4_b_reference_sheet_in_both_orders() {
    let n5 = fixtures::n5();
    let n5_ordinals = fixtures::source_ordinals(&n5.module);
    let n14 = fixtures::n14();
    let n14_ordinals = fixtures::source_ordinals(&n14.module);
    let (rc, rc_owner, _) = h5::tests::recursive_current_origin_fixture();
    let cases = [
        ("N5", n5.module, n5_ordinals, [8, 10, 2, 2, 0, 2, 2]),
        ("N14", n14.module, n14_ordinals, [26, 44, 3, 5, 0, 5, 5]),
        ("RC", rc, vec![(rc_owner, 1)], RC),
    ];
    let mode = EntryDerivationModeV1::Baseline;
    let off = AuthorityObservationV1::disabled();
    for (name, module, ordinals, hand) in cases {
        assert_bootstrap(name, &module);
        let checked = census_walk(&module);
        assert_eq!(checked, totals(hand), "{name}: hand-derived totals");
        let sources = h5::tests::sources(&module, &ordinals);
        let products = native_route(&module, &sources, Some(&checked))
            .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
        let order: Vec<DefId> = products
            .shadow
            .recursive_current
            .iter()
            .map(|authority| authority.helper)
            .collect();
        assert_eq!(
            order.iter().copied().collect::<BTreeSet<_>>(),
            recursive_helpers(&module),
            "{name}: B's helper population"
        );
        assert_eq!(order.len(), recursive_helpers(&module).len(), "{name}");
        let forward = {
            let _guard = hook(None);
            hooks::record();
            let stored = subject::derive_subject_requirements_totals_observed(
                &module,
                &products.shadow,
                &products.traversal,
                &products.ordinary,
                mode,
                Some(&checked),
                &off,
            )
            .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
            assert_eq!(stored, products.subjects, "{name}");
            references(&hooks::events())
        };
        assert_eq!(
            forward,
            reference_sheet(&module, &order, false),
            "{name}: forward"
        );
        let reverse = {
            let _guard = hook(None);
            hooks::record();
            subject::independently_reconstruct_subject_requirements_totals_observed(
                &module,
                &products.shadow,
                &products.traversal,
                &products.ordinary,
                &products.subjects,
                mode,
                Some(&checked),
                &off,
            )
            .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
            references(&hooks::events())
        };
        let reversed: Vec<DefId> = order.iter().rev().copied().collect();
        assert_eq!(
            reverse,
            reference_sheet(&module, &reversed, true),
            "{name}: reverse"
        );
        let expected: usize = forward
            .iter()
            .map(|(helper, _)| recursive_origins(&module, *helper))
            .sum();
        let actual = products
            .subjects
            .requirements
            .iter()
            .filter(|requirement| {
                requirement.rule == h5::GeneratedCallableRuleV1::CurrentClosureReference
            })
            .count();
        assert_eq!(
            actual, expected,
            "{name}: CurrentClosureReference requirements"
        );
        println!(
            "C4S3_R1_B_SHEET subject={name} helpers={order:?} references={} requirements={actual}",
            forward.len()
        );
    }
}

/// C-S3-4, omission. N5's helper scan in B forward (checked run 4, natively
/// and in P) skips its first Current occurrence, [0, 0], at step 0 under the
/// first occurrence of the shared call, before the tally; I1, the census and
/// both A products are untouched. The same node is still emitted at [1, 0],
/// so only a path-counting tally sees the omission. Natively B refuses at
/// its W_cc reconciliation; in P the collapsed FrozenSourceFailure is
/// reported at FrozenSourceDerivation after five checked runs, the owner
/// restored and the prefix kept. This is not a W_cc tamper.
#[test]
fn c4s3_r1_c_s3_4_omitted_current_closure_refuses_natively_and_owning() {
    let fixtures::N5 {
        module,
        helper,
        owner: _,
        call,
    } = fixtures::n5();
    assert_bootstrap("N5", &module);
    let ordinals = fixtures::source_ordinals(&module);
    let sources = h5::tests::sources(&module, &ordinals);
    let checked = census_walk(&module);
    assert_eq!(checked, totals([8, 10, 2, 2, 0, 2, 2]));
    let skip = Hook::Skip {
        run: 4,
        owner: helper,
        parent: call,
        step: 0,
    };
    {
        let _guard = hook(Some(skip));
        hooks::record();
        assert_eq!(
            native_route(&module, &sources, Some(&checked)).err(),
            Some((
                3,
                Refusal::Subject(I2bSubjectError::SourceScanMismatch {
                    check: ScanCheck::Reconcile,
                    field: ScanField::CurrentClosureWork,
                })
            ))
        );
        assert_eq!(references(&hooks::events()), vec![(helper, vec![1, 0])]);
        assert_eq!(hooks::checked_runs(), 5);
    }
    let owned = prepare_owned(module, ordinals, Mutation::None, Some(skip));
    let events = owned.events.clone();
    let (error, trace, runs) = rejected(owned);
    assert_eq!(error, I2paErrorV1::FrozenSourceFailure);
    assert_eq!(runs, (5, 5));
    assert!(!trace.frozen_inputs_derived);
    assert_eq!(references(&events), vec![(helper, vec![1, 0])]);
}

// ---------------------------------------------------------------------------
// B-S3-1: B's helper-entry requests (X19, X20, X21, X9's Operation 4)
// ---------------------------------------------------------------------------

/// B's four helper-entry requests at its first helper h (the first of I1's
/// recursive_current, which B forward walks in order): E2's Read and Write of
/// |produced(h)| (R2 X19, X20), E3's Operation 1 (R2 X21) and
/// definition_protocol's Operation 4 (R1 X9's representative). |produced(h)|
/// is h's owner identity length in the before run's shadow. Natively, B
/// forward runs alone on checked inputs; in P, the same request is the first
/// entry to its boundary, in checked run 4.
fn helper_entry_controls(name: &str, module: MonoCatModule, ordinals: Vec<(DefId, u32)>) {
    assert_bootstrap(name, &module);
    let checked = census_walk(&module);
    let sources = h5::tests::sources(&module, &ordinals);
    let products = native_route(&module, &sources, Some(&checked))
        .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
    let first = products
        .shadow
        .recursive_current
        .first()
        .expect("a recursive helper")
        .helper;
    let produced = products.shadow.owners[&first].canonical_bytes().len();
    let rows = [
        (
            "X19",
            "c4 helper copy",
            AuthorityWorkV1::CanonicalByteRead,
            C4WindowResource::SourceCanonicalBytes,
            produced,
        ),
        (
            "X20",
            "c4 helper copy",
            AuthorityWorkV1::CanonicalByteWrite,
            C4WindowResource::CanonicalOutputBytes,
            produced,
        ),
        (
            "X21",
            "c4 helper usage",
            AuthorityWorkV1::Operation,
            C4WindowResource::ReconstructionWork,
            1,
        ),
        (
            "X9-Op4",
            "c4 helper protocol",
            AuthorityWorkV1::Operation,
            C4WindowResource::ReconstructionWork,
            4,
        ),
    ];
    let mode = EntryDerivationModeV1::Baseline;
    for (row, boundary, work, resource, amount) in rows {
        for limit in [amount, amount - 1] {
            let (observer, state) = window_observer(boundary, 0, work, limit);
            let _guard = hook(None);
            hooks::record();
            let result = subject::derive_subject_requirements_totals_observed(
                &module,
                &products.shadow,
                &products.traversal,
                &products.ordinary,
                mode,
                Some(&checked),
                &observer,
            );
            let w = state.borrow();
            let at = w
                .at_entry
                .unwrap_or_else(|| panic!("{name} {row}: the window opened"));
            if limit == amount {
                assert_eq!(
                    result.as_ref().ok(),
                    Some(&products.subjects),
                    "{name} {row}: exact"
                );
                assert!(w.exited && w.spent == amount, "{name} {row}: {w:?}");
                assert_eq!(observer.failure(), None, "{name} {row}");
                continue;
            }
            assert_eq!(
                result.err(),
                Some(I2bSubjectError::Identity(
                    h5::I1Error::ObservationInterrupted
                )),
                "{name} {row}"
            );
            assert_eq!(
                observer.failure(),
                Some(AuthorityObservationFailureV1::Limit {
                    resource: "C4-S3 R1 boundary window",
                    limit,
                })
            );
            assert_eq!(w.denied, Some((work, amount)), "{name} {row}");
            assert!(!w.exited, "{name} {row}");
            assert_eq!(
                w.marks.last(),
                Some(&(boundary, false)),
                "{name} {row}: refused inside its own boundary"
            );
            assert!(
                !w.marks
                    .iter()
                    .any(|(label, _)| *label == "c4 scan predicate"),
                "{name} {row}: h's scan never started"
            );
            assert!(
                references(&hooks::events()).is_empty(),
                "{name} {row}: no reference"
            );
            let admitted: Vec<(AuthorityWorkV1, usize)> = if row == "X20" {
                vec![(AuthorityWorkV1::CanonicalByteRead, amount)]
            } else {
                Vec::new()
            };
            assert_eq!(
                &w.debits[at..],
                admitted.as_slice(),
                "{name} {row}: the window's admitted requests"
            );
            if row == "X21" {
                assert!(w.marks.contains(&("c4 helper copy", true)), "copy made");
            }
            if row == "X9-Op4" {
                assert!(w.marks.contains(&("c4 helper usage", true)), "E3 admitted");
            }
        }
        let run = |mutation| prepare_owned(module.clone(), ordinals.clone(), mutation, None);
        let bounded = owning_window(&run, boundary, 0, resource, amount);
        assert_eq!(
            bounded.start,
            r2::helper_prefix(name, row),
            "{name} {row}: independent cumulative prefix"
        );
        assert_eq!(
            bounded.short_runs,
            (5, 5),
            "{name} {row}: refused in B forward, checked run 4"
        );
        assert!(
            references(&bounded.short_events)
                .iter()
                .all(|(helper, _)| *helper != first),
            "{name} {row}: h's scan never ran"
        );
        println!(
            "C4S3_R1_B_ENTRY subject={name} row={row} helper={first:?} amount={amount} start={}",
            bounded.start
        );
    }
}

/// B-S3-1 on N14: three recursive helpers with pairwise unequal produced
/// identity lengths (R2 section 4.1); the first helper of R is whichever I1
/// orders first, with its own length.
#[test]
fn c4s3_r1_b_s3_1_helper_entry_windows_n14() {
    let n14 = fixtures::n14();
    assert_bootstrap("N14", &n14.module);
    let ordinals = fixtures::source_ordinals(&n14.module);
    let sources = h5::tests::sources(&n14.module, &ordinals);
    let shadow = h5::derive_shadow_totals_observed(
        &n14.module,
        &sources,
        None,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    let lengths: BTreeSet<usize> = n14
        .helpers
        .iter()
        .map(|helper| shadow.owners[helper].canonical_bytes().len())
        .collect();
    assert_eq!(lengths.len(), 3, "N14: three unequal produced lengths");
    helper_entry_controls("N14", n14.module, ordinals);
}

/// B-S3-1 on N5: one recursive helper whose Current node has two paths.
#[test]
fn c4s3_r1_b_s3_1_helper_entry_windows_n5() {
    let n5 = fixtures::n5();
    let ordinals = fixtures::source_ordinals(&n5.module);
    helper_entry_controls("N5", n5.module, ordinals);
}

// ---------------------------------------------------------------------------
// B-S3-1: A-1 and A-3a requests (X12 to X15)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum AStage {
    Traversal,
    Ordinary,
}

/// One native A forward call on checked inputs (the bootstrap present; the
/// terminal comparator runs after the window) with a window on the
/// `occurrence`-th entry to `boundary`, which prices one Operation request.
fn a_native_window(
    name: &str,
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    stage: AStage,
    boundary: &'static str,
    amount: usize,
) {
    assert_bootstrap(name, module);
    let checked = census_walk(module);
    let sources = h5::tests::sources(module, ordinals);
    let products = native_route(module, &sources, Some(&checked))
        .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
    for limit in [amount, amount - 1] {
        let (observer, state) = window_observer(boundary, 0, AuthorityWorkV1::Operation, limit);
        let result = match stage {
            AStage::Traversal => origin::derive_origin_replay_totals_observed(
                module,
                &products.shadow,
                Some(&checked),
                &observer,
            )
            .map(|replay| replay == products.traversal),
            AStage::Ordinary => origin::derive_ordinary_origin_replay_totals_observed(
                module,
                &products.shadow,
                Some(&checked),
                &observer,
            )
            .map(|replay| replay == products.ordinary),
        };
        let w = state.borrow();
        let at = w
            .at_entry
            .unwrap_or_else(|| panic!("{name} {boundary}: the window opened"));
        if limit == amount {
            assert_eq!(result, Ok(true), "{name} {boundary}: exact");
            assert!(w.exited && w.spent == amount, "{name} {boundary}: {w:?}");
        } else {
            assert_eq!(
                result,
                Err(I2bOriginError::Identity(
                    h5::I1Error::ObservationInterrupted
                )),
                "{name} {boundary}"
            );
            assert_eq!(w.denied, Some((AuthorityWorkV1::Operation, amount)));
            assert!(!w.exited, "{name} {boundary}");
            assert!(w.debits[at..].is_empty(), "{name} {boundary}: one request");
        }
    }
}

/// X12 and X13 on R-W2. Its two capture-free Curry occurrences, [1, 0, 0]
/// and [1, 0, 1], are its only constructions, so |rel| = L_tot = 2 and every
/// construction path has length 3. X12: A-1's site rule, Operation 40; in P,
/// I1 forward pass 2 enters the site rule L_tot times first, so A's first is
/// entry L_tot. X13: the relation-search precharge, |rel| * (5 + ceil(3 / 4))
/// = 12, A's first. Both refuse in A traversal forward (checked run 2).
#[test]
fn c4s3_r1_x12_x13_a1_site_rule_and_relation_search_rw2() {
    let (module, _) = h5::tests::occurrence_origin_fixture(0);
    let ordinals = ordinals_of(&module);
    let relations = expected_relations(&module);
    assert_eq!(relations.len(), 2);
    assert!(
        relations
            .iter()
            .all(|(_, path, _, tag, _)| path.len() == 3 && *tag == 0)
    );
    let search = relations.len() * (5 + 3usize.div_ceil(4));
    assert_eq!(search, 12);
    a_native_window(
        "R-W2",
        &module,
        &ordinals,
        AStage::Traversal,
        "c4 site rule",
        40,
    );
    a_native_window(
        "R-W2",
        &module,
        &ordinals,
        AStage::Traversal,
        "c4 relation search",
        search,
    );
    for (boundary, occurrence, amount) in [
        ("c4 site rule", relations.len(), 40),
        ("c4 relation search", 0, search),
    ] {
        let bounded = owning_window(
            &rw2_run,
            boundary,
            occurrence,
            C4WindowResource::ReconstructionWork,
            amount,
        );
        assert_eq!(
            bounded.start,
            r2::a_prefix("R-W2", boundary),
            "independent cumulative A prefix"
        );
        assert_eq!(
            bounded.short_runs,
            (3, 3),
            "{boundary}: A traversal forward"
        );
    }
}

/// X14 on RC: its helper's Current node at [1, 0] is a CurrentClosure
/// construction visit of A's traversal replay. The current-site rule,
/// Operation 40, then the recursive_current search, |recursive_current| + 1
/// = 2 (one helper with recursive authority). Both refuse in A traversal
/// forward (checked run 2).
#[test]
fn c4s3_r1_x14_a1_current_site_and_recursive_search_rc() {
    let (module, owner, _) = h5::tests::recursive_current_origin_fixture();
    let ordinals = vec![(owner, 1)];
    let search = recursive_helpers(&module).len() + 1;
    assert_eq!(search, 2);
    for (boundary, amount) in [("c4 current site", 40), ("c4 recursive search", search)] {
        a_native_window(
            "RC",
            &module,
            &ordinals,
            AStage::Traversal,
            boundary,
            amount,
        );
        let bounded = owning_window(
            &rc_run,
            boundary,
            0,
            C4WindowResource::ReconstructionWork,
            amount,
        );
        assert_eq!(
            bounded.start,
            r2::a_prefix("RC", boundary),
            "independent cumulative A prefix"
        );
        assert_eq!(
            bounded.short_runs,
            (3, 3),
            "{boundary}: A traversal forward"
        );
    }
}

/// A raw module declares no source entry, application, tail transfer or
/// generated let binding, so the transport census selects nothing and its
/// call map is empty (source_entry_transport.rs `reconstruct_inner`).
fn assert_no_transport_source(module: &MonoCatModule) {
    assert!(module.source_entry_references.is_empty());
    assert!(module.source_applications.is_empty());
    assert!(module.source_tail_transfers.is_empty());
    assert!(module.generated_let_bindings.is_empty());
}

/// X15 on OOI (node branch) and CA (construction branch): A-3a's base,
/// Operation 16; the transport probe, transport_lookup_work(|calls|) =
/// |calls| + 1 = 1 (no transport source, so no transport call); the node
/// lookup, Operation 4; and on CA the construction branch's site rule,
/// Operation 40. A-3a runs only in the ordinary calls: each refuses in A
/// ordinary forward (checked run 3).
#[test]
fn c4s3_r1_x15_a3a_base_probe_node_and_construction() {
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    assert_no_transport_source(&ooi);
    let ooi_ordinals = vec![(ooi_owner, 1)];
    for (boundary, amount) in [
        ("c4 protocol base", 16),
        ("c4 protocol probe", 1),
        ("c4 protocol node", 4),
    ] {
        a_native_window(
            "OOI",
            &ooi,
            &ooi_ordinals,
            AStage::Ordinary,
            boundary,
            amount,
        );
        let bounded = owning_window(
            &ooi_run,
            boundary,
            0,
            C4WindowResource::ReconstructionWork,
            amount,
        );
        assert_eq!(
            bounded.start,
            r2::a_prefix("OOI", boundary),
            "independent cumulative A prefix"
        );
        assert_eq!(
            bounded.short_runs,
            (4, 4),
            "OOI {boundary}: A ordinary forward"
        );
    }
    let (ca, ca_owner, _, _) = fixtures::ca(false);
    assert_no_transport_source(&ca);
    a_native_window(
        "CA",
        &ca,
        &[(ca_owner, 1)],
        AStage::Ordinary,
        "c4 protocol construction",
        40,
    );
    let bounded = owning_window(
        &ca_run,
        "c4 protocol construction",
        0,
        C4WindowResource::ReconstructionWork,
        40,
    );
    assert_eq!(
        bounded.start,
        r2::a_prefix("CA", "c4 protocol construction"),
        "independent cumulative A prefix"
    );
    assert_eq!(bounded.short_runs, (4, 4), "CA: A ordinary forward");
}

/// X15's transport-hit boundary on G-W1: the first use that a transport call
/// decides pays Operation 4 for its helper's protocol. Natively the window
/// bounds A ordinary forward on the bootstrap-present module; in P the G-W1
/// owning route refuses in A ordinary forward (checked run 3).
#[test]
fn c4s3_r1_x15_a3a_transport_hit_w1() {
    fixtures::with_stack(|| {
        let typed = fixtures::acquire_text(fixtures::W1);
        let mut module = typed.module().clone();
        module.callable_topology = Some(build_topology(&module).unwrap());
        let sources = h5::SourceOwnerAuthoritySetV1::production(&module).unwrap();
        let checked = census_walk(&module);
        let off = AuthorityObservationV1::disabled();
        let shadow = h5::derive_shadow_with_order_totals_observed(
            &module,
            &sources,
            h5::I1Limits::default(),
            h5::TraversalOrder::Forward,
            EntryDerivationModeV1::EntryV1,
            Some(&checked),
            &off,
        )
        .unwrap();
        let untouched =
            origin::derive_ordinary_origin_replay_totals_observed(&module, &shadow, None, &off)
                .unwrap();
        for limit in [4, 3] {
            let (observer, state) =
                window_observer("c4 protocol hit", 0, AuthorityWorkV1::Operation, limit);
            let result = origin::derive_ordinary_origin_replay_totals_observed(
                &module, &shadow, None, &observer,
            );
            let w = state.borrow();
            assert!(w.at_entry.is_some(), "a transport call decides a use");
            if limit == 4 {
                assert_eq!(result.as_ref().ok(), Some(&untouched));
                assert!(w.exited);
            } else {
                assert_eq!(
                    result.err(),
                    Some(I2bOriginError::Identity(
                        h5::I1Error::ObservationInterrupted
                    ))
                );
                assert_eq!(w.denied, Some((AuthorityWorkV1::Operation, 4)));
            }
        }
        let bounded = owning_window(
            &w1_run,
            "c4 protocol hit",
            0,
            C4WindowResource::ReconstructionWork,
            4,
        );
        assert_eq!(
            bounded.start,
            r2::w1_prefix(&module),
            "W1 independently priced cumulative start"
        );
        assert_eq!(bounded.short_runs, (4, 4), "G-W1: A ordinary forward");
    });
}

// ---------------------------------------------------------------------------
// C-S3-3: A-3a's declared-protocol branches, each alone
// ---------------------------------------------------------------------------

/// A-3a's branch marks in one A ordinary call: each A-3a call opens with its
/// base, then probes, then takes a hit, or the construction branch (and
/// returns there at a construction site), or the construction then the node.
fn a3a_branches(marks: &[(&'static str, bool)]) -> Vec<Vec<&'static str>> {
    let mut out: Vec<Vec<&'static str>> = Vec::new();
    for (label, after) in marks {
        if *after || !label.starts_with("c4 protocol") {
            continue;
        }
        if *label == "c4 protocol base" {
            out.push(Vec::new());
        }
        out.last_mut()
            .expect("A-3a opens with its base")
            .push(*label);
    }
    out
}

const HIT: [&str; 3] = ["c4 protocol base", "c4 protocol probe", "c4 protocol hit"];
const CONSTRUCTION: [&str; 3] = [
    "c4 protocol base",
    "c4 protocol probe",
    "c4 protocol construction",
];
const NODE: [&str; 4] = [
    "c4 protocol base",
    "c4 protocol probe",
    "c4 protocol construction",
    "c4 protocol node",
];

/// Declares a second protocol, Bool to Bool, distinct from every fixture
/// protocol, and returns its callable object.
fn other_callable(module: &mut MonoCatModule) -> SemanticObjectId {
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
    module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(other))
}

/// One changed fact: `node`'s signature declares the second protocol of
/// `other_callable` from the same source object.
fn declare_other_protocol(module: &mut MonoCatModule, node: MonoCatId) {
    let target = other_callable(module);
    let source = module.node_semantic_signatures[node]
        .as_ref()
        .expect("the node declares a signature")
        .source;
    module.node_semantic_signatures[node] = Some(SemanticMorphismSignature { source, target });
}

/// OOI with one changed fact: the closure's node signature declares a second,
/// distinct protocol while the flow still carries the first (the mutation of
/// `c4s3_p0_4_node_signature_declares_the_ordinary_protocol`).
fn ooi_node_mismatch(module: &MonoCatModule, owner: DefId) -> MonoCatModule {
    let mut changed = module.clone();
    changed.callable_topology = None;
    let closure = ooi_closure(&changed, owner);
    declare_other_protocol(&mut changed, closure);
    changed
}

/// C-S3-3, node signature alone (OOI). Positive: native bytes are equal with
/// the bootstrap absent and present, and every A-3a call takes the node
/// branch. One-fact mismatch: with the bootstrap absent A-3a refuses
/// (OrdinaryCandidateFlowProtocolMismatch); with it present, the owning
/// route's fresh bootstrap runs first and its own decision is recorded: its
/// refusal unchanged, or else A-3a's refusal collapsed by P in A ordinary
/// forward.
#[test]
fn c4s3_r1_c_s3_3_node_alone_cells() {
    let (module, owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let ordinals = vec![(owner, 1)];
    let sources = h5::tests::sources(&module, &ordinals);
    let present = native_forward(&module, &sources).unwrap();
    let mut absent = module.clone();
    absent.callable_topology = None;
    assert_eq!(
        native_forward(&absent, &sources).as_ref().ok(),
        Some(&present)
    );
    let (observer, state) = logging_observer();
    origin::derive_ordinary_origin_replay_totals_observed(
        &module,
        &present.shadow,
        None,
        &observer,
    )
    .unwrap();
    let branches = a3a_branches(&state.borrow().marks);
    assert!(!branches.is_empty());
    assert!(
        branches.iter().all(|branch| *branch == NODE),
        "{branches:?}"
    );
    let changed = ooi_node_mismatch(&module, owner);
    let shadow = h5::derive_shadow_totals_observed(
        &changed,
        &sources,
        None,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    assert_eq!(
        origin::derive_native_ordinary_origin_replay_for_test(&changed, &shadow).err(),
        Some(I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)
    );
    let bootstrap = build_topology(&changed);
    println!(
        "C4S3_R1_C_S3_3 node_mismatch bootstrap={:?}",
        bootstrap.as_ref().map(|_| ())
    );
    let owned = prepare_owned(changed, ordinals, Mutation::None, None);
    match bootstrap {
        Err(error) => bootstrap_refused(owned, error),
        Ok(_) => {
            let (error, _, runs) = rejected(owned);
            assert_eq!(error, I2paErrorV1::FrozenSourceFailure);
            assert_eq!(runs, (4, 4), "A-3a refuses in A ordinary forward");
        }
    }
}

/// C-S3-3, construction alone (CA): no transport and no node signature on
/// the Curry at the closure. Positive: native bytes are equal with the
/// bootstrap absent and present, the use records the helper's protocol, and
/// every A-3a call returns at the construction branch. The one-fact mismatch
/// (the Curry's node signature declares a second protocol) cannot reach
/// A-3a: the declared and the flow protocol are the same helper's, so the
/// earlier site rule refuses it, I1's InvalidSourceConstructionSite with the
/// bootstrap absent and the bootstrap's ConstructionProtocolMismatch with it
/// present. On the owning route it never reaches P: the typed fixture
/// boundary every raw subject crosses first (`typed_preserving_original`,
/// then `semantic_signature::validate_existing`) checks a Curry's declared
/// callable against its helper's protocol and refuses the twin by panicking
/// (HelperCallableProtocolMismatch). That is the twin's first refusal there,
/// recorded here and not repaired; the panic message is expected output.
#[test]
fn c4s3_r1_c_s3_3_construction_alone_cells() {
    let (module, owner, helper, _) = fixtures::ca(false);
    assert!(module.callable_topology.is_some(), "CA's bootstrap");
    let ordinals = vec![(owner, 1)];
    let sources = h5::tests::sources(&module, &ordinals);
    let present = native_forward(&module, &sources).unwrap();
    let mut absent = module.clone();
    absent.callable_topology = None;
    assert_eq!(
        native_forward(&absent, &sources).as_ref().ok(),
        Some(&present)
    );
    let protocol = module.callable_signatures.by_definition[helper].expect("helper protocol");
    assert_eq!(present.ordinary.invocations.len(), 1);
    assert_eq!(present.ordinary.invocations[0].local_protocol, protocol);
    let (observer, state) = logging_observer();
    origin::derive_ordinary_origin_replay_totals_observed(
        &module,
        &present.shadow,
        None,
        &observer,
    )
    .unwrap();
    let branches = a3a_branches(&state.borrow().marks);
    assert!(!branches.is_empty());
    assert!(
        branches.iter().all(|branch| *branch == CONSTRUCTION),
        "{branches:?}"
    );
    let (changed, _, _, _) = fixtures::ca(true);
    assert!(changed.callable_topology.is_none());
    let changed_sources = h5::tests::sources(&changed, &ordinals);
    assert_eq!(
        h5::derive_shadow_totals_observed(
            &changed,
            &changed_sources,
            None,
            &AuthorityObservationV1::disabled(),
        )
        .err(),
        Some(h5::I1Error::InvalidSourceConstructionSite)
    );
    let bootstrap = match build_topology(&changed) {
        Err(error) => error,
        Ok(_) => panic!("the bootstrap admitted the construction mismatch"),
    };
    assert!(matches!(
        bootstrap,
        CallableMaterializationError::ConstructionProtocolMismatch { .. }
    ));
    println!("C4S3_R1_C_S3_3 construction_mismatch: the typed fixture boundary panics next");
    let typed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        typed_preserving_original(changed)
    }));
    let Err(payload) = typed else {
        panic!("the typed fixture boundary admitted the construction mismatch");
    };
    let message = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert!(
        message.contains("real semantic fixture boundary")
            && message.contains("HelperCallableProtocolMismatch"),
        "{message}"
    );
}

/// C-S3-3, transport helper alone (G-W1), positive cell: the native ordinary
/// product is the same with the bootstrap absent and present, and at least
/// one A-3a call is decided by a transport call's helper. The one-fact
/// mismatch cell is not constructible from source: the flow at a transported
/// use is read from the residual relation of the same helper (CO
/// `transport_origin_observed`), so a change to that helper's protocol moves
/// the declared and the flow protocol together; only a transport-map tamper
/// (a hook) could separate them.
#[test]
fn c4s3_r1_c_s3_3_transport_alone_positive_w1() {
    fixtures::with_stack(|| {
        let typed = fixtures::acquire_text(fixtures::W1);
        let absent = typed.module().clone();
        let mut present = absent.clone();
        present.callable_topology = Some(build_topology(&present).unwrap());
        let sources = h5::SourceOwnerAuthoritySetV1::production(&absent).unwrap();
        let off = AuthorityObservationV1::disabled();
        let shadow = h5::derive_shadow_with_order_totals_observed(
            &absent,
            &sources,
            h5::I1Limits::default(),
            h5::TraversalOrder::Forward,
            EntryDerivationModeV1::EntryV1,
            None,
            &off,
        )
        .unwrap();
        let native =
            origin::derive_native_ordinary_origin_replay_for_test(&absent, &shadow).unwrap();
        let (observer, state) = logging_observer();
        let observed = origin::derive_ordinary_origin_replay_totals_observed(
            &present, &shadow, None, &observer,
        )
        .unwrap();
        assert_eq!(observed, native);
        let branches = a3a_branches(&state.borrow().marks);
        assert!(branches.iter().any(|branch| *branch == HIT), "{branches:?}");
        assert!(
            branches
                .iter()
                .all(|branch| *branch == HIT || *branch == CONSTRUCTION || *branch == NODE),
            "{branches:?}"
        );
        println!("C4S3_R1_C_S3_3 W1 branches={branches:?}");
    });
}

// ---------------------------------------------------------------------------
// C-S3-5 (S3-T4): source-rule refusals, and the bootstrap first
// ---------------------------------------------------------------------------

/// S3-T4. Four one-fact twins: N11 with a repeated binder, N11 missing one
/// capture authority, ST whose static reference's node signature declares a
/// second protocol, and ST with its static reference retargeted to a valid
/// global initializer whose root is no Curry or Fix. Each crosses P's typed
/// fixture boundary, which reads neither capture authorities nor a
/// Constant's signature and accepts a well-formed initializer. (CA's
/// construction protocol mismatch does not cross it; C-S3-3's construction
/// cells record that refusal.) With the bootstrap absent, native I1 refuses
/// at the site by its source rule. On the owning route the fresh bootstrap
/// runs first and its refusal is reported unchanged, before any metered
/// work.
#[test]
fn c4s3_r1_s3_t4_source_rule_refusals_with_the_bootstrap_first() {
    let off = AuthorityObservationV1::disabled();
    let (base, owner) = h5::tests::curry_fixture(false, 2);
    let site = base.definitions[owner].root;
    let MonoCatNode::CatCurry { captures, .. } = &base.graph.nodes[site] else {
        panic!("N11's root is its Curry");
    };
    let binders = captures.clone();
    let mut repeated = base.clone();
    if let MonoCatNode::CatCurry { captures, .. } = &mut repeated.graph.nodes[site] {
        captures[1] = captures[0];
    }
    let mut missing = base.clone();
    assert!(
        missing
            .capture_source_authorities
            .remove(&(site, binders[1]))
            .is_some()
    );
    let (st, st_owner, st_helper) = h5::tests::static_reference_origin_fixture();
    let reference = occurrence_node(&st, st_owner, &[1, 0]);
    assert!(matches!(
        st.graph.nodes[reference],
        MonoCatNode::CatConstant(_)
    ));
    let mut mismatched = st.clone();
    declare_other_protocol(&mut mismatched, reference);
    // A well-formed initializer (Unit to Unit, the initializer-entry facts the
    // typed boundary checks) with a protocol, so that Baseline I1 reaches the
    // site rule before any definition-protocol refusal.
    let mut invalid = st;
    let unit = invalid
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let initializer = invalid.callable_signatures.declare(CallableEntrySignature {
        domain: unit,
        codomain: unit,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: invalid.callable_signatures.pure_effects,
    });
    let bad_root = invalid
        .graph
        .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
    let bad = invalid.definitions.push(MonoCatDefinition {
        name: "origin.static.bad".into(),
        kind: DefinitionKind::GlobalInitializer,
        user_parameter_count: 0,
        root: bad_root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    invalid.callable_signatures.by_definition[bad] = Some(initializer);
    invalid.callable_signatures.outputs_by_definition[bad] = Some(unit);
    invalid.node_semantic_signatures[bad_root] = Some(SemanticMorphismSignature {
        source: unit,
        target: unit,
    });
    invalid.static_definition_targets[reference] = Some(bad);
    let cases = [
        (
            "repeated binder",
            repeated,
            vec![(owner, 1)],
            h5::I1Error::InvalidSourceCapture,
        ),
        (
            "missing capture authority",
            missing,
            vec![(owner, 1)],
            h5::I1Error::InvalidSourceCapture,
        ),
        (
            "static reference protocol mismatch",
            mismatched,
            vec![(st_owner, 1), (st_helper, 2)],
            h5::I1Error::InvalidSourceConstructionSite,
        ),
        (
            "invalid static target",
            invalid,
            vec![(st_owner, 1), (st_helper, 2), (bad, 3)],
            h5::I1Error::InvalidSourceConstructionSite,
        ),
    ];
    for (name, mut module, ordinals, expected) in cases {
        module.callable_topology = None;
        let sources = h5::tests::sources(&module, &ordinals);
        assert_eq!(
            h5::derive_shadow_totals_observed(&module, &sources, None, &off).err(),
            Some(expected),
            "{name}: the native source rule"
        );
        let bootstrap = match build_topology(&module) {
            Err(error) => error,
            Ok(_) => panic!("{name}: the bootstrap admitted the twin"),
        };
        println!("C4S3_R1_T4 case={name} bootstrap={bootstrap:?}");
        bootstrap_refused(
            prepare_owned(module, ordinals, Mutation::None, None),
            bootstrap,
        );
    }
}

// ---------------------------------------------------------------------------
// B-S3-3: K2 release snapshots, K3 logical windows, X18 placement
// ---------------------------------------------------------------------------

/// Every adjacent release pair of `name` in the log: its snapshots are equal
/// (a release spends and refunds nothing). Returns how many there are.
fn release_pairs(log: &[(&'static str, bool, I2paReadinessCountersV1)], name: &str) -> usize {
    let mut count = 0;
    for (index, (label, after, snapshot)) in log.iter().enumerate() {
        if *label != name || *after {
            continue;
        }
        let (next_label, next_after, next_snapshot) = log[index + 1];
        assert_eq!(
            (next_label, next_after),
            (name, true),
            "{name}: adjacent pair"
        );
        assert_eq!(
            next_snapshot, *snapshot,
            "{name}: the release spends and refunds nothing"
        );
        count += 1;
    }
    count
}

/// K2 on R-W2: snapshots around each checked scan's end, the BB index drop
/// and the ScanTotals drop are equal, and no counter ever decreases along
/// the log. Untampered: ten scan releases, one index release between A
/// ordinary forward's and B forward's, then the totals release after the
/// last scan. A refusal in A traversal forward (checked run 2) still
/// releases the totals once, after the two completed scans; one in I1
/// reverse pass 1 (checked run 5) after five scans and the index.
#[test]
fn c4s3_r1_k2_release_snapshots_refund_nothing() {
    for (installed, scans, index) in [
        (None, 10, 1),
        (
            Some(Hook::Totals {
                run: 2,
                field: ScanField::Occurrences,
                delta: 1,
            }),
            2,
            0,
        ),
        (
            Some(Hook::Totals {
                run: 5,
                field: ScanField::PathElements,
                delta: -1,
            }),
            5,
            1,
        ),
    ] {
        let (module, _) = h5::tests::occurrence_origin_fixture(0);
        let ordinals = ordinals_of(&module);
        let owned = prepare_owned(module, ordinals, Mutation::C4BoundaryLog, installed);
        let log = owned.trace.borrow().boundary_log.clone();
        assert_eq!(
            release_pairs(&log, "c4 source scan release"),
            scans,
            "{installed:?}"
        );
        assert_eq!(
            release_pairs(&log, "c4 uniqueness index release"),
            index,
            "{installed:?}"
        );
        assert_eq!(
            release_pairs(&log, "c4 scan totals release"),
            1,
            "{installed:?}"
        );
        for pair in log.windows(2) {
            let (earlier, later) = (pair[0].2.values(), pair[1].2.values());
            assert!(
                earlier.iter().zip(later.iter()).all(|(e, l)| l >= e),
                "{installed:?}: no counter decreases between boundaries"
            );
        }
        let entries = |name: &str| -> Vec<usize> {
            log.iter()
                .enumerate()
                .filter(|(_, (label, after, _))| *label == name && !*after)
                .map(|(position, _)| position)
                .collect()
        };
        let scan_at = entries("c4 source scan release");
        let totals_at = entries("c4 scan totals release");
        assert!(totals_at[0] > *scan_at.last().expect("a scan release"));
        if index == 1 {
            let index_at = entries("c4 uniqueness index release")[0];
            assert!(scan_at[3] < index_at && index_at < scan_at[4]);
        }
    }
}

/// N8 (R0 corpus): one scalar Function whose root is a chain of seventy
/// Compose nodes over a three-way Select of one Identity leaf, so max_depth
/// is 71 with fanout 3 on the deepest parent (the scanner tests' `deep()`
/// shape), with one scalar protocol.
fn n8_chain() -> MonoCatModule {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let leaf = fixtures::node_of(&mut module, MonoCatNode::CatIdentity);
    let mut top = fixtures::node_of(
        &mut module,
        MonoCatNode::CatSelect {
            cond: leaf,
            then_branch: leaf,
            else_branch: leaf,
        },
    );
    for _ in 0..70 {
        top = fixtures::node_of(
            &mut module,
            MonoCatNode::CatCompose {
                outer: top,
                inner: leaf,
            },
        );
    }
    fixtures::define(&mut module, top, "n8.chain", DefinitionKind::Function);
    fixtures::annotate_scalar(&mut module, &[]);
    module.callable_topology = Some(build_topology(&module).expect("N8 bootstrap"));
    module
}

fn n8_run(mutation: Mutation) -> Owned {
    let module = n8_chain();
    let ordinals = fixtures::source_ordinals(&module);
    prepare_owned(module, ordinals, mutation, None)
}

/// K3, logical windows against Delta and U (no allocator claim). R-W2
/// (shared nodes at several paths; T_u = 3, O_u = 0): every full checked run
/// keeps at most, and here exactly, max_depth + 1 frames and max_depth path
/// ordinals; B's helper runs keep none (no recursive helper); BB builds one
/// index of U = max(T_u, O_u) entries, after A ordinary forward's scan and
/// before reverse F. N8: every full run reaches the reserved 72 frames and 71
/// ordinals.
#[test]
fn c4s3_r1_k3_logical_windows_against_delta_and_u() {
    let (module, _) = h5::tests::occurrence_origin_fixture(0);
    let checked = census_walk(&module);
    let depth = checked.maximum_depth;
    let owned = rw2_run(Mutation::None);
    for run in [0, 1, 2, 3, 5, 6, 7, 8] {
        assert_eq!(window_at(&owned, run), (depth + 1, depth), "R-W2 run {run}");
    }
    for run in [4, 9] {
        assert_eq!(window_at(&owned, run), (0, 0), "R-W2 run {run}");
    }
    let u = expected_uses(&module, true)
        .len()
        .max(expected_uses(&module, false).len());
    let index: Vec<usize> = owned
        .events
        .iter()
        .filter_map(|event| match event {
            hooks::Event::Index { entries } => Some(*entries),
            _ => None,
        })
        .collect();
    assert_eq!(index, vec![u]);
    let at = owned
        .events
        .iter()
        .position(|event| matches!(event, hooks::Event::Index { .. }))
        .expect("the index tap");
    assert!(
        owned.events[..at].contains(&hooks::Event::Predicate { run: Some(3) }),
        "after A ordinary forward's scan"
    );
    assert!(
        !owned.events[..at].contains(&hooks::Event::Predicate { run: Some(5) }),
        "before reverse F"
    );
    let n8 = n8_chain();
    assert_eq!(census_walk(&n8), totals([144, 5183, 71, 0, 0, 0, 0]));
    let owned = n8_run(Mutation::None);
    for run in [0, 1, 2, 3, 5, 6, 7, 8] {
        assert_eq!(window_at(&owned, run), (72, 71), "N8 run {run}");
    }
    assert!(
        !owned
            .events
            .iter()
            .any(|event| matches!(event, hooks::Event::Index { .. })),
        "N8 has no A use"
    );
}

/// X18 (B-S3-3), refusal-placement evidence only. The operand at the peak
/// coordinate is P's own computed R_pre, not an independent derivation: no
/// independently enumerated N8 operand sheet exists yet, and the R1 ACCOUNT
/// routes it. With that operand as the allowance P passes; one below it, P
/// refuses at the existing R_pre coordinate before F: no scanner run, no F,
/// the owner restored and the prefix kept. N8 here has T_u = O_u = 0.
#[test]
fn c4s3_r1_x18_placement_only_r_pre_refuses_before_f() {
    let baseline = n8_run(Mutation::None);
    let computed = baseline.trace.borrow().computed.expect("R_pre computed");
    println!("C4S3_R1_X18 N8 computed_r_pre={computed} (not an independent operand)");
    let exact = n8_run(Mutation::C4FullLimit {
        expected: computed,
        limit: computed,
    });
    assert_eq!(outcome(&exact), outcome(&baseline));
    let short = n8_run(Mutation::C4FullLimit {
        expected: computed,
        limit: computed - 1,
    });
    let (error, trace, runs) = rejected(short);
    assert_eq!(
        error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "C4 R_pre owning control",
            limit: computed - 1,
        }
    );
    assert_eq!(runs, (0, 0));
    assert!(!trace.protected_entered && !trace.frozen_inputs_derived);
}

// ---------------------------------------------------------------------------
// C-S3-5 (S3-I1): the P route with the original bootstrap absent
// ---------------------------------------------------------------------------

/// S3-I1 at the owning boundary. P builds its fresh bootstrap first whether
/// or not the source carries an original topology; the original is only
/// restored. With it absent, R-W2 and OOI run the same scans with the same
/// effects to the same outcome, and prepared witnesses are equal; the absent
/// original stays absent. (Counters are not compared: the original's
/// resident records enter R_pre.)
#[test]
fn c4s3_r1_s3_i1_p_absent_original_bootstrap_matches_present() {
    let (rw2, _) = h5::tests::occurrence_origin_fixture(0);
    let rw2_ordinals = ordinals_of(&rw2);
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    for (name, module, ordinals) in [
        ("R-W2", rw2, rw2_ordinals),
        ("OOI", ooi, vec![(ooi_owner, 1)]),
    ] {
        assert!(module.callable_topology.is_some());
        let mut absent_module = module.clone();
        absent_module.callable_topology = None;
        let present = prepare_owned(module, ordinals.clone(), Mutation::None, None);
        let absent = prepare_owned(absent_module, ordinals, Mutation::None, None);
        assert_eq!(outcome(&present), outcome(&absent), "{name}");
        assert_eq!(present.runs, absent.runs, "{name}");
        assert_eq!(present.events, absent.events, "{name}");
        if name == "R-W2" {
            assert_eq!(outcome(&present), "prepared");
        }
        if let (PrivateI2paPrepareResultV1::Prepared(p), PrivateI2paPrepareResultV1::Prepared(a)) =
            (&present.result, &absent.result)
        {
            assert_eq!(
                format!("{:?}", p.exact_witness),
                format!("{:?}", a.exact_witness),
                "{name}"
            );
            assert_eq!(
                format!("{:?}", p.behavior_witness),
                format!("{:?}", a.behavior_witness),
                "{name}"
            );
            assert_eq!(
                format!("{:?}", p.binding),
                format!("{:?}", a.binding),
                "{name}"
            );
            assert!(p.source.module().callable_topology.is_some());
            assert!(a.source.module().callable_topology.is_none(), "{name}");
        }
        println!("C4S3_R1_S3_I1 subject={name} outcome={}", outcome(&present));
    }
}

// ---------------------------------------------------------------------------
// C-S3-5 (S3-E1): genuine sheets in both orders
// ---------------------------------------------------------------------------

/// One construction relation: owner, path, node, kind tag, helper, the
/// helper's declared protocol and, for a Curry, its ordered capture paths.
#[derive(Debug, PartialEq)]
struct SheetRelation {
    owner: DefId,
    path: Vec<u16>,
    node: MonoCatId,
    kind: u8,
    helper: DefId,
    protocol: Option<CallableEntrySignatureId>,
    captures: Vec<LogicalCapturePath>,
}

/// CM's static target rule, restated: a global initializer forwards to its
/// root Curry's or Fix's helper; any other definition is its own target.
fn static_target(module: &MonoCatModule, declared: DefId) -> DefId {
    let data = &module.definitions[declared];
    if data.kind != DefinitionKind::GlobalInitializer {
        return declared;
    }
    match module.graph.nodes[data.root] {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => func,
        _ => panic!("a static reference to a global initializer without a callable root"),
    }
}

fn sort_sheet(sheet: &mut [SheetRelation]) {
    sheet.sort_by(|left, right| {
        (left.owner, &left.path, left.node).cmp(&(right.owner, &right.path, right.node))
    });
}

/// The relation sheet from source shape alone.
fn source_relation_sheet(module: &MonoCatModule) -> Vec<SheetRelation> {
    let mut out = Vec::new();
    for (owner, path, value) in occurrences(module) {
        let (kind, helper) = match &module.graph.nodes[value] {
            MonoCatNode::CatCurry { func, .. } => (0, *func),
            MonoCatNode::CatFix { func } => (1, *func),
            MonoCatNode::CatUncurry { func } => (2, *func),
            MonoCatNode::CatConstant(_) => match module
                .static_definition_targets
                .get(value)
                .and_then(|target| *target)
            {
                Some(declared) => (3, static_target(module, declared)),
                None => continue,
            },
            _ => continue,
        };
        let captures = match &module.graph.nodes[value] {
            MonoCatNode::CatCurry { captures, .. } => captures
                .iter()
                .map(|binder| LogicalCapturePath {
                    owner_definition: owner,
                    source_binder: *binder,
                    source: match module.capture_source_authorities[&(value, *binder)] {
                        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal } => {
                            CaptureSource::LocalLexicalBinder { lexical_ordinal }
                        }
                        CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal } => {
                            CaptureSource::CurrentEnvironmentSlot { capture_ordinal }
                        }
                    },
                    projections: Box::new([]),
                    mode: CaptureModeRequirement::ByValue,
                })
                .collect(),
            _ => Vec::new(),
        };
        out.push(SheetRelation {
            owner,
            path,
            node: value,
            kind,
            helper,
            protocol: module
                .callable_signatures
                .by_definition
                .get(helper)
                .and_then(|protocol| *protocol),
            captures,
        });
    }
    sort_sheet(&mut out);
    out
}

/// The same sheet as I1 published it, with each relation's capture contract.
fn shadow_relation_sheet(shadow: &h5::ShadowCallableUsageAuthorityV1) -> Vec<SheetRelation> {
    let mut out: Vec<SheetRelation> = shadow
        .relations
        .constructions
        .iter()
        .map(|relation| SheetRelation {
            owner: relation.owner,
            path: relation.path.to_vec(),
            node: relation.node,
            kind: kind_tag(relation.kind),
            helper: relation.helper,
            protocol: Some(relation.protocol_ref.local),
            captures: shadow
                .capture_contracts
                .iter()
                .find(|contract| contract.construction == relation.construction)
                .map(|contract| contract.ordered_logical_capture_paths.to_vec())
                .unwrap_or_default(),
        })
        .collect();
    sort_sheet(&mut out);
    out
}

fn per_owner(module: &MonoCatModule, uses: &[(DefId, Vec<u16>)]) -> BTreeMap<DefId, usize> {
    let mut out: BTreeMap<DefId, usize> = module
        .definitions
        .keys()
        .map(|definition| (definition, 0))
        .collect();
    for (owner, _) in uses {
        *out.get_mut(owner).expect("a defined owner") += 1;
    }
    out
}

/// One genuine subject's sheets (EntryV1, production authority, checked
/// totals from the independent census walk). I1 in both orders, with the
/// bootstrap absent and present, against the source relation sheet,
/// protocols and capture paths included. A's products against the use
/// sheets, natively without the bootstrap and with it, and in reverse; the
/// per-owner E_T and E_O and the zero-use owners. B's references in both
/// orders against the CurrentClosure sheet.
fn genuine_sheet(name: &str, text: &str) {
    let typed = fixtures::acquire_text(text);
    let absent = typed.module().clone();
    let sources = h5::SourceOwnerAuthoritySetV1::production(&absent).unwrap();
    module_sheet(name, &absent, &sources, EntryDerivationModeV1::EntryV1);
}

pub(in super::super) fn id_sheet(
    name: &str,
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    entry_v1: bool,
) {
    let mut absent = module.clone();
    absent.callable_topology = None;
    let sources = h5::tests::sources(&absent, ordinals);
    module_sheet(
        name,
        &absent,
        &sources,
        if entry_v1 {
            EntryDerivationModeV1::EntryV1
        } else {
            EntryDerivationModeV1::Baseline
        },
    );
}

fn module_sheet(
    name: &str,
    absent: &MonoCatModule,
    sources: &h5::SourceOwnerAuthoritySetV1,
    mode: EntryDerivationModeV1,
) {
    let mut present = absent.clone();
    present.callable_topology =
        Some(build_topology(&present).unwrap_or_else(|error| panic!("{name}: {error:?}")));
    let off = AuthorityObservationV1::disabled();
    let checked = census_walk(&absent);
    let i1 = |module: &MonoCatModule, order| {
        h5::derive_shadow_with_order_totals_observed(
            module,
            &sources,
            h5::I1Limits::default(),
            order,
            mode,
            Some(&checked),
            &off,
        )
        .unwrap_or_else(|error| panic!("{name}: {error:?}"))
    };
    let forward = i1(&absent, h5::TraversalOrder::Forward);
    let reverse = i1(&absent, h5::TraversalOrder::Reverse);
    assert_eq!(forward, i1(&present, h5::TraversalOrder::Forward), "{name}");
    assert!(reverse.root == forward.root, "{name}: reverse I1 root");
    let sheet = source_relation_sheet(&absent);
    assert_eq!(
        shadow_relation_sheet(&forward),
        sheet,
        "{name}: forward relations"
    );
    assert_eq!(
        shadow_relation_sheet(&reverse),
        sheet,
        "{name}: reverse relations"
    );
    let traversal =
        origin::derive_origin_replay_totals_observed(&present, &forward, Some(&checked), &off)
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let ordinary = origin::derive_ordinary_origin_replay_totals_observed(
        &present,
        &forward,
        Some(&checked),
        &off,
    )
    .unwrap_or_else(|error| panic!("{name}: {error:?}"));
    assert_eq!(
        origin::derive_native_origin_replay_for_test(&absent, &forward)
            .as_ref()
            .ok(),
        Some(&traversal),
        "{name}"
    );
    assert_eq!(
        origin::derive_native_ordinary_origin_replay_for_test(&absent, &forward)
            .as_ref()
            .ok(),
        Some(&ordinary),
        "{name}"
    );
    origin::independently_reconstruct_origin_replay_totals_observed(
        &present,
        &forward,
        &traversal,
        Some(&checked),
        &off,
    )
    .unwrap_or_else(|error| panic!("{name}: {error:?}"));
    origin::independently_reconstruct_ordinary_origin_replay_totals_observed(
        &present,
        &forward,
        &ordinary,
        Some(&checked),
        &off,
    )
    .unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let mut traversal_uses: Vec<_> = traversal
        .invocations
        .iter()
        .map(|use_| (use_.owner_definition, use_.structural_occurrence.to_vec()))
        .collect();
    traversal_uses.sort();
    let mut ordinary_uses: Vec<_> = ordinary
        .invocations
        .iter()
        .map(|use_| (use_.owner_definition, use_.structural_occurrence.to_vec()))
        .collect();
    ordinary_uses.sort();
    assert_eq!(traversal_uses, expected_uses(&absent, true), "{name}: T");
    assert_eq!(ordinary_uses, expected_uses(&absent, false), "{name}: O");
    let e_t = per_owner(&absent, &traversal_uses);
    let e_o = per_owner(&absent, &ordinary_uses);
    let zero_use: Vec<DefId> = absent
        .definitions
        .keys()
        .filter(|definition| e_t[definition] == 0 && e_o[definition] == 0)
        .collect();
    let order: Vec<DefId> = forward
        .recursive_current
        .iter()
        .map(|authority| authority.helper)
        .collect();
    assert_eq!(
        order.iter().copied().collect::<BTreeSet<_>>(),
        recursive_helpers(&absent),
        "{name}: B's helpers"
    );
    let (stored, forward_references) = {
        let _guard = hook(None);
        hooks::record();
        let stored = subject::derive_subject_requirements_totals_observed(
            &absent,
            &forward,
            &traversal,
            &ordinary,
            mode,
            Some(&checked),
            &off,
        )
        .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        (stored, references(&hooks::events()))
    };
    assert_eq!(
        forward_references,
        reference_sheet(&absent, &order, false),
        "{name}: forward references"
    );
    let reverse_references = {
        let _guard = hook(None);
        hooks::record();
        subject::independently_reconstruct_subject_requirements_totals_observed(
            &absent,
            &forward,
            &traversal,
            &ordinary,
            &stored,
            mode,
            Some(&checked),
            &off,
        )
        .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        references(&hooks::events())
    };
    let reversed: Vec<DefId> = order.iter().rev().copied().collect();
    assert_eq!(
        reverse_references,
        reference_sheet(&absent, &reversed, true),
        "{name}: reverse references"
    );
    println!(
        "C4S3_R1_SHEET subject={name} totals={checked:?} relations={} E_T={e_t:?} E_O={e_o:?} zero_use={zero_use:?} helpers={order:?} references={}",
        sheet.len(),
        forward_references.len()
    );
}

/// C-S3-5, the genuine W1, W5_TAIL, FC and MA sheets. A make_adder sheet is
/// not a claim that its owning preparation succeeds. The ID corpus
/// (i3d_paired_inputs.rs) is not reachable from these paths; see the R1
/// disposition.
#[test]
fn c4s3_r1_c_s3_5_genuine_sheets_in_both_orders() {
    fixtures::with_stack(|| {
        for (name, text) in [
            ("W1", fixtures::W1),
            ("W5_TAIL", fixtures::W5_TAIL),
            ("FC", fixtures::FC),
            ("MA", fixtures::MA),
        ] {
            genuine_sheet(name, text);
        }
    });
}

// ---------------------------------------------------------------------------
// B-S3-2: the S3-B1 family census, after side (R1 tree only)
// ---------------------------------------------------------------------------

/// One family's measured debits in P's boundary log: its entries and, per
/// coordinate, the changes summed over each entry and its exit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Family {
    entries: usize,
    work: usize,
    records: usize,
    source_bytes: usize,
    output_bytes: usize,
    ordering: usize,
}

/// The boundary log folded by name. No R1 mark nests within its own name; an
/// entry already open for its name keeps its first snapshot.
fn families(
    log: &[(&'static str, bool, I2paReadinessCountersV1)],
) -> BTreeMap<&'static str, Family> {
    let mut open: BTreeMap<&'static str, I2paReadinessCountersV1> = BTreeMap::new();
    let mut out: BTreeMap<&'static str, Family> = BTreeMap::new();
    for (name, after, snapshot) in log {
        let family = out.entry(*name).or_default();
        if !*after {
            family.entries += 1;
            open.entry(*name).or_insert(*snapshot);
        } else if let Some(start) = open.remove(name) {
            family.work += snapshot.reconstruction_work - start.reconstruction_work;
            family.records += snapshot.source_records - start.source_records;
            family.source_bytes += snapshot.source_canonical_bytes - start.source_canonical_bytes;
            family.output_bytes += snapshot.canonical_output_bytes - start.canonical_output_bytes;
            family.ordering += snapshot.canonical_ordering_work - start.canonical_ordering_work;
        }
    }
    out
}

/// The S3-B1 populations of one subject (R1 ACCOUNT section 1 and R2 section
/// 4.3, as R1's ACCOUNT section 3 lists them), from the test-local
/// enumerators, the published V4 and the before run's shadow.
#[derive(Debug, Default)]
struct Populations {
    d: usize,
    o_tot: usize,
    s_all: usize,
    m: usize,
    d_r: usize,
    o_r: usize,
    s_r: usize,
    l_tot: usize,
    curry_binders: usize,
    cap: usize,
    t_u: usize,
    o_u: usize,
    t_max: usize,
    o_max: usize,
    indexes: usize,
    produced: usize,
    k_all: usize,
    k_cfu: usize,
    k_st: usize,
    k_cc: usize,
    sem: usize,
    p_cc: usize,
}

fn populations(module: &MonoCatModule, sources: &h5::SourceOwnerAuthoritySetV1) -> Populations {
    populations_selected(module, sources, EntryDerivationModeV1::Baseline)
}

fn populations_selected(
    module: &MonoCatModule,
    sources: &h5::SourceOwnerAuthoritySetV1,
    mode: EntryDerivationModeV1,
) -> Populations {
    let all = occurrences(module);
    let helpers = recursive_helpers(module);
    let weight = |value: MonoCatId| {
        let mut children = 0usize;
        module.graph.nodes[value].visit_children(|_| children += 1);
        children * (children + 1)
    };
    let mut p = Populations {
        d: module.definitions.len(),
        o_tot: all.len(),
        s_all: all.iter().map(|(_, _, value)| weight(*value)).sum(),
        m: all
            .iter()
            .map(|(owner, _, value)| (*owner, *value))
            .collect::<BTreeSet<_>>()
            .len(),
        d_r: helpers.len(),
        o_r: all
            .iter()
            .filter(|(owner, _, _)| helpers.contains(owner))
            .count(),
        s_r: all
            .iter()
            .filter(|(owner, _, _)| helpers.contains(owner))
            .map(|(_, _, value)| weight(*value))
            .sum(),
        ..Populations::default()
    };
    let relations = source_relation_sheet(module);
    let authorities = module.capture_source_authorities.len();
    p.l_tot = relations.len();
    for relation in &relations {
        let binders = relation.captures.len();
        p.curry_binders += binders;
        p.cap += (0..binders)
            .map(|ordinal| 8 + ordinal + authorities)
            .sum::<usize>();
    }
    let traversal = expected_uses(module, true);
    let ordinary = expected_uses(module, false);
    p.t_u = traversal.len();
    p.o_u = ordinary.len();
    p.t_max = traversal
        .iter()
        .map(|(_, path)| path.len())
        .max()
        .unwrap_or(0);
    p.o_max = ordinary
        .iter()
        .map(|(_, path)| path.len())
        .max()
        .unwrap_or(0);
    p.indexes = usize::from(traversal.len() >= 2) + usize::from(ordinary.len() >= 2);
    let shadow = h5::derive_shadow_with_order_selected_observed(
        module,
        sources,
        h5::I1Limits::default(),
        h5::TraversalOrder::Forward,
        mode,
        &AuthorityObservationV1::disabled(),
    )
    .expect("the before run's shadow");
    let produced = |helper: &DefId| shadow.owners[helper].canonical_bytes().len();
    p.produced = helpers.iter().map(produced).sum();
    let topology = module.callable_topology.as_ref().expect("the published V4");
    for construction in topology.constructions().values() {
        p.k_all += 1;
        match construction.kind {
            CallableConstructionKind::Curry
            | CallableConstructionKind::Uncurry
            | CallableConstructionKind::Fix => {
                p.k_cfu += 1;
                p.sem += shadow.semantic.protocols[&construction.protocol]
                    .canonical_bytes()
                    .len();
            }
            CallableConstructionKind::StaticDefinitionReference => {
                p.k_st += 1;
                p.sem += shadow.semantic.protocols[&construction.protocol]
                    .canonical_bytes()
                    .len();
            }
            CallableConstructionKind::CurrentClosure => {
                p.k_cc += 1;
                p.p_cc += produced(&construction.helper_definition);
            }
        }
    }
    p
}

/// B-S3-2, the after side of S3-B1, in the R1 tree only (the before tree has
/// no marks). Per subject it prints the static populations, V4's populations
/// for the removed families, and every family's measured entries and debits
/// from P's boundary log. Where a family's population is static its entries
/// and debits must equal the sheet: the scanner's loop steps over 14 full and
/// 5 helper scans (F-1's multiplicities), the ten checked releases, the I1
/// capture binders (2 Cap), and B's helper entry in five runs. The dynamic
/// A-1 and A-3a families are measured and labelled as such. These checks need
/// the complete F and D route, so they run only when the subject prepares.
/// R1's ACCOUNT section 3 gives the reconciliation with the two-build counters.
#[test]
fn c4s3_r1_b1_family_census() {
    let (rw2, _) = h5::tests::occurrence_origin_fixture(0);
    let rw2_ordinals = ordinals_of(&rw2);
    let (st, st_owner, st_helper) = h5::tests::static_reference_origin_fixture();
    let (n11, n11_owner) = h5::tests::curry_fixture(false, 2);
    let n5 = fixtures::n5();
    let n5_ordinals = fixtures::source_ordinals(&n5.module);
    let n14 = fixtures::n14();
    let n14_ordinals = fixtures::source_ordinals(&n14.module);
    let (n15, _) = fixtures::n15();
    let n15_ordinals = fixtures::source_ordinals(&n15);
    let (rc, rc_owner, _) = h5::tests::recursive_current_origin_fixture();
    let (ooi, ooi_owner) = h5::tests::open_ordinary_indirect_origin_fixture();
    let (ca, ca_owner, _, _) = fixtures::ca(false);
    let subjects = vec![
        ("R-W2", rw2, rw2_ordinals),
        ("ST", st, vec![(st_owner, 1), (st_helper, 2)]),
        ("N11", n11, vec![(n11_owner, 1)]),
        ("N5", n5.module, n5_ordinals),
        ("N14", n14.module, n14_ordinals),
        ("N15", n15, n15_ordinals),
        ("RC", rc, vec![(rc_owner, 1)]),
        ("OOI", ooi, vec![(ooi_owner, 1)]),
        ("CA", ca, vec![(ca_owner, 1)]),
    ];
    for (name, module, ordinals) in subjects {
        if module.callable_topology.is_none() {
            // The subject's first refusal is its bootstrap's: recorded, and
            // the other subjects still run.
            println!(
                "C4S3_R1_B1 subject={name} bootstrap_refused={:?}",
                build_topology(&module).err()
            );
            continue;
        }
        let sources = h5::tests::sources(&module, &ordinals);
        let p = populations(&module, &sources);
        let owned = prepare_owned(module, ordinals, Mutation::C4BoundaryLog, None);
        let log = owned.trace.borrow().boundary_log.clone();
        let measured = families(&log);
        let ended = outcome(&owned);
        println!(
            "C4S3_R1_B1 subject={name} outcome={ended} runs={:?} populations={p:?}",
            owned.runs
        );
        for (family, values) in &measured {
            if family.starts_with("c4 ") {
                println!("C4S3_R1_B1 subject={name} family={family:?} measured={values:?}");
            }
        }
        if ended != "prepared" {
            continue;
        }
        let get = |family: &str| measured.get(family).copied().unwrap_or_default();
        let predicate = get("c4 scan predicate");
        assert_eq!(
            predicate.entries,
            14 * (2 * p.o_tot - p.d) + 5 * (2 * p.o_r - p.d_r),
            "{name}: loop steps over 14 full and 5 helper scans"
        );
        assert_eq!(predicate.work, predicate.entries, "{name}");
        assert_eq!(get("c4 source scan release").entries, 10, "{name}");
        let binders = get("c4 capture binder");
        assert_eq!(
            (binders.entries, binders.work),
            (2 * p.curry_binders, 2 * p.cap),
            "{name}: I1 forward and reverse capture binders"
        );
        let copy = get("c4 helper copy");
        assert_eq!(
            (copy.entries, copy.source_bytes, copy.output_bytes),
            (5 * p.d_r, 5 * p.produced, 5 * p.produced),
            "{name}: E2 in five B runs"
        );
        let usage = get("c4 helper usage");
        assert_eq!(
            (usage.entries, usage.work),
            (5 * p.d_r, 5 * p.d_r),
            "{name}"
        );
        let protocol = get("c4 helper protocol");
        assert_eq!(
            (protocol.entries, protocol.work),
            (5 * p.d_r, 20 * p.d_r),
            "{name}"
        );
        for (family, unit) in [
            ("c4 site rule", 40),
            ("c4 current site", 40),
            ("c4 protocol base", 16),
            ("c4 protocol hit", 4),
            ("c4 protocol node", 4),
        ] {
            let values = get(family);
            assert_eq!(values.work, unit * values.entries, "{name}: {family}");
        }
        assert!(get("c4 site rule").entries >= 2 * p.l_tot, "{name}");
        let base = get("c4 protocol base").entries;
        assert_eq!(get("c4 protocol probe").entries, base, "{name}");
        assert_eq!(
            get("c4 protocol hit").entries + get("c4 protocol construction").entries,
            base,
            "{name}"
        );
        assert_eq!(
            get("c4 recursive search").entries,
            get("c4 current site").entries,
            "{name}"
        );
        assert_eq!(
            get("c4 uniqueness index release").entries,
            p.indexes,
            "{name}"
        );
    }
}

/// A's accounting extension covers the same four textual inputs and test
/// allowances as the matched two-build dump. Refusals are observations;
/// a full-success formula is applied only to genuinely prepared routes.
#[test]
fn c4s3_r1_b1_genuine_family_census() {
    fixtures::with_stack(|| {
        for (name, text) in [
            ("W1", fixtures::W1),
            ("W5_TAIL", fixtures::W5_TAIL),
            ("FC", fixtures::FC),
            ("MA", fixtures::MA),
        ] {
            let typed = fixtures::acquire_text(text);
            let mut module = typed.module().clone();
            module.callable_topology = Some(build_topology(&module).unwrap());
            let sources = h5::SourceOwnerAuthoritySetV1::production(&module).unwrap();
            let p = populations_selected(&module, &sources, EntryDerivationModeV1::EntryV1);
            let owned = text_run(text, Mutation::C4BoundaryLog);
            let log = owned.trace.borrow().boundary_log.clone();
            let measured = families(&log);
            let ended = outcome(&owned);
            println!(
                "C4S3_R1_B1 subject={name} outcome={ended} runs={:?} populations={p:?}",
                owned.runs
            );
            for (family, values) in &measured {
                if family.starts_with("c4 ") {
                    println!("C4S3_R1_B1 subject={name} family={family:?} measured={values:?}");
                }
            }
        }
    });
}
