//! C4 Slice 3 scanner, site-rule, capture and hook controls (C4-S3-PATCH-01).
//!
//! Every control here is NOT RUN at proposal delivery. All fixtures are raw
//! (class R) and never stand in for genuine textual coverage. Expected
//! populations, tallies and debit schedules come from the test-local
//! enumerator below: it recurses over `visit_children`, applies the census
//! predicates (i2p_b12_census.rs structural_census) and the R1/R2 account
//! rules, and calls none of the scanner, the site rule, CM's topology rules or
//! BB. Hand-derived literals cross-check the enumerator on each fixture.

use super::hooks::{self, Hook};
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{OwnershipConvention, SemanticMorphismSignature};
use crate::pcg::ids::{BoundId, EvidenceId};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use smallvec::smallvec;
use std::cell::RefCell;
use std::rc::Rc;

/// Resets this thread's hook state when a control ends, even on panic, so a
/// serial test runner never carries a hook into another test.
struct HookGuard;

impl Drop for HookGuard {
    fn drop(&mut self) {
        hooks::install(None);
    }
}

fn hook(installed: Option<Hook>) -> HookGuard {
    hooks::install(installed);
    HookGuard
}

fn node(graph: &mut MonoCatGraph, value: MonoCatNode) -> MonoCatId {
    graph.add_node(value, SourceAnchor::Synthetic)
}

fn add_definition(
    module: &mut MonoCatModule,
    name: &str,
    kind: DefinitionKind,
    root: MonoCatId,
) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: 1,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    })
}

// ---------------------------------------------------------------------------
// Independent enumerator and account model
// ---------------------------------------------------------------------------

type Visit = (DefId, Vec<u16>, MonoCatId);

fn children(module: &MonoCatModule, value: MonoCatId) -> Vec<MonoCatId> {
    let mut out = Vec::new();
    module.graph.nodes[value].visit_children(|child| out.push(child));
    out
}

fn ordinals(count: usize, reverse: bool) -> Vec<usize> {
    if reverse {
        (0..count).rev().collect()
    } else {
        (0..count).collect()
    }
}

fn label(ordinal: usize) -> u16 {
    u16::try_from(ordinal).expect("fixture child ordinal fits u16")
}

/// The preorder tree unfolding of `owners`, in that owner order, with
/// increasing child ordinals forward and decreasing ordinals in reverse.
fn expected_visits(module: &MonoCatModule, owners: &[DefId], reverse: bool) -> Vec<Visit> {
    fn walk(
        module: &MonoCatModule,
        owner: DefId,
        value: MonoCatId,
        path: &mut Vec<u16>,
        reverse: bool,
        out: &mut Vec<Visit>,
    ) {
        out.push((owner, path.clone(), value));
        let kids = children(module, value);
        for ordinal in ordinals(kids.len(), reverse) {
            path.push(label(ordinal));
            walk(module, owner, kids[ordinal], path, reverse, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    for owner in owners {
        let root = module.definitions[*owner].root;
        walk(module, *owner, root, &mut Vec::new(), reverse, &mut out);
    }
    out
}

/// The six census walk scalars plus S = sum of c(c + 1) over occurrences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tallies {
    occurrences: usize,
    path_elements: usize,
    maximum_depth: usize,
    direct_calls: usize,
    iterations: usize,
    current_closures: usize,
    child_work: usize,
}

fn tallies(module: &MonoCatModule, visits: &[Visit]) -> Tallies {
    let mut out = Tallies::default();
    for (_, path, value) in visits {
        out.occurrences += 1;
        out.path_elements += path.len();
        out.maximum_depth = out.maximum_depth.max(path.len());
        match &module.graph.nodes[*value] {
            MonoCatNode::CatEval { closure, .. } => {
                if matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure) {
                    out.direct_calls += 1;
                }
            }
            MonoCatNode::CatApplyStatic { .. } | MonoCatNode::CatTailRec { .. } => {
                out.direct_calls += 1;
            }
            MonoCatNode::CatIterate { .. } => out.iterations += 1,
            MonoCatNode::CatCurrentClosure => out.current_closures += 1,
            _ => {}
        }
        let count = children(module, *value).len();
        out.child_work += count * (count + 1);
    }
    out
}

fn totals_from(tallies: Tallies, current_closure_work: usize) -> ScanTotals {
    ScanTotals {
        occurrences: tallies.occurrences,
        path_elements: tallies.path_elements,
        maximum_depth: tallies.maximum_depth,
        direct_calls: tallies.direct_calls,
        iterations: tallies.iterations,
        current_closures: tallies.current_closures,
        current_closure_work,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Capacity,
    Entry,
    Record,
    Visit,
    /// R1: the frame read and comparison that selects the next child.
    NextTest,
    Lookup,
    Push,
    /// R1: the frame read and comparison that finds the frame exhausted.
    ExhaustedTest,
    Pop,
    Close,
}

#[derive(Clone, Debug)]
struct Planned {
    step: Step,
    work: AuthorityWorkV1,
    amount: usize,
    owner: Option<DefId>,
    path: Vec<u16>,
}

/// The R1/R2 account's debit order for one run, with R1's C-S3-1 split: each
/// loop step first admits the frame read and comparison (Operation 1), then
/// pays its remainder before its effect, c for the child lookup or 2 for the
/// two pops (per-step totals c + 1 and 3 are unchanged). `close` is Some(6)
/// for a full checked run, Some(1) for a helper checked run and None without
/// totals (no capacity and no reconciliation debit).
fn plan(
    module: &MonoCatModule,
    owners: &[DefId],
    reverse: bool,
    close: Option<usize>,
) -> Vec<Planned> {
    fn at(step: Step, work: AuthorityWorkV1, amount: usize, owner: DefId, path: &[u16]) -> Planned {
        Planned {
            step,
            work,
            amount,
            owner: Some(owner),
            path: path.to_vec(),
        }
    }
    fn walk(
        module: &MonoCatModule,
        owner: DefId,
        value: MonoCatId,
        path: &mut Vec<u16>,
        reverse: bool,
        out: &mut Vec<Planned>,
    ) {
        let operation = AuthorityWorkV1::Operation;
        out.push(at(
            Step::Record,
            AuthorityWorkV1::RecordVisit,
            1,
            owner,
            path,
        ));
        out.push(at(Step::Visit, operation, 32, owner, path));
        let kids = children(module, value);
        let count = kids.len();
        for ordinal in ordinals(count, reverse) {
            path.push(label(ordinal));
            out.push(at(Step::NextTest, operation, 1, owner, path));
            out.push(at(Step::Lookup, operation, count, owner, path));
            out.push(at(Step::Push, operation, 4, owner, path));
            walk(module, owner, kids[ordinal], path, reverse, out);
            path.pop();
        }
        out.push(at(Step::ExhaustedTest, operation, 1, owner, path));
        out.push(at(Step::Pop, operation, 2, owner, path));
    }
    let operation = AuthorityWorkV1::Operation;
    let mut out = Vec::new();
    if close.is_some() {
        out.push(Planned {
            step: Step::Capacity,
            work: operation,
            amount: 2,
            owner: None,
            path: Vec::new(),
        });
    }
    for owner in owners {
        out.push(at(Step::Entry, operation, 16, *owner, &[]));
        let root = module.definitions[*owner].root;
        walk(module, *owner, root, &mut Vec::new(), reverse, &mut out);
    }
    if let Some(amount) = close {
        out.push(Planned {
            step: Step::Close,
            work: operation,
            amount,
            owner: None,
            path: Vec::new(),
        });
    }
    out
}

fn planned_debits(planned: &[Planned]) -> Vec<(AuthorityWorkV1, usize)> {
    planned.iter().map(|p| (p.work, p.amount)).collect()
}

fn operation_sum(debits: &[(AuthorityWorkV1, usize)]) -> usize {
    debits
        .iter()
        .filter(|(work, _)| *work == AuthorityWorkV1::Operation)
        .map(|(_, amount)| amount)
        .sum()
}

fn record_visits(debits: &[(AuthorityWorkV1, usize)]) -> usize {
    debits
        .iter()
        .filter(|(work, _)| *work == AuthorityWorkV1::RecordVisit)
        .map(|(_, amount)| amount)
        .sum()
}

// ---------------------------------------------------------------------------
// Observer and run harness
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Ledger {
    debits: Vec<(AuthorityWorkV1, usize)>,
    denied: Option<(AuthorityWorkV1, usize)>,
    after_refusal: usize,
}

/// Records every debit in order. `deny` refuses the debit at that index (one
/// short of its amount) and nothing else; the observer's failure is sticky.
fn ledger(deny: Option<usize>) -> (AuthorityObservationV1, Rc<RefCell<Ledger>>) {
    let trace = Rc::new(RefCell::new(Ledger::default()));
    let sink = trace.clone();
    let attempts = trace.clone();
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut t = sink.borrow_mut();
        if deny == Some(t.debits.len()) {
            t.denied = Some((work, amount));
            return Err(AuthorityObservationFailureV1::Limit {
                resource: "C4-S3 scanner control",
                limit: amount.saturating_sub(1),
            });
        }
        t.debits.push((work, amount));
        Ok(())
    })
    .with_charge_attempt(move |_, _, failed| {
        if failed {
            attempts.borrow_mut().after_refusal += 1;
        }
    });
    (observer, trace)
}

/// One scanner run over `owners` in the given order, closed by the full or
/// the helper reconciliation. Returns every visit handed to the consumer.
fn run(
    module: &MonoCatModule,
    observer: &AuthorityObservationV1,
    totals: Option<&ScanTotals>,
    owners: &[DefId],
    reverse: bool,
    helpers: bool,
) -> (Vec<Visit>, Result<(), ScanFailure>) {
    let order = if reverse {
        TraversalOrder::Reverse
    } else {
        TraversalOrder::Forward
    };
    let mut visits = Vec::new();
    let result = (|| -> Result<(), ScanFailure> {
        let mut scan = SourceScan::new(module, observer, totals, order)?;
        for owner in owners {
            scan.owner(*owner, |visit| -> Result<(), ScanFailure> {
                visits.push((visit.owner, visit.path.to_vec(), visit.node));
                Ok(())
            })?;
        }
        if helpers {
            scan.reconcile_helpers()
        } else {
            scan.reconcile_full()
        }
    })();
    (visits, result)
}

fn in_order(owners: &[DefId], reverse: bool) -> Vec<DefId> {
    let mut out = owners.to_vec();
    if reverse {
        out.reverse();
    }
    out
}

fn guard(field: ScanField) -> Result<(), ScanFailure> {
    Err(ScanFailure::Mismatch {
        check: ScanCheck::Guard,
        field,
    })
}

fn reconcile(field: ScanField) -> Result<(), ScanFailure> {
    Err(ScanFailure::Mismatch {
        check: ScanCheck::Reconcile,
        field,
    })
}

// ---------------------------------------------------------------------------
// Fixtures (all R)
// ---------------------------------------------------------------------------

struct Mixed {
    module: MonoCatModule,
    helper: DefId,
    first: DefId,
    second: DefId,
}

/// R: a helper whose tree holds one CurrentClosure and one static call; an
/// owner with a three-way Select, an Iterate, a direct CurrentClosure call
/// with three children and a shared subtree; and an owner that reaches the
/// shared subtree (an ordinary Eval of a capture-free Curry) at two paths.
fn mixed() -> Mixed {
    let helper = DefId::new(0);
    let mut graph = MonoCatGraph::new();
    let leaf = node(&mut graph, MonoCatNode::CatIdentity);
    let current = node(&mut graph, MonoCatNode::CatCurrentClosure);
    let curry = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![],
        },
    );
    let call = node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: helper,
            args: leaf,
        },
    );
    let iterate = node(
        &mut graph,
        MonoCatNode::CatIterate {
            step: leaf,
            capture_components: 0,
        },
    );
    let direct = node(
        &mut graph,
        MonoCatNode::CatEval {
            closure: current,
            arguments: smallvec![leaf, call],
        },
    );
    let ordinary = node(
        &mut graph,
        MonoCatNode::CatEval {
            closure: curry,
            arguments: smallvec![leaf],
        },
    );
    let select = node(
        &mut graph,
        MonoCatNode::CatSelect {
            cond: leaf,
            then_branch: iterate,
            else_branch: direct,
        },
    );
    let shared = node(
        &mut graph,
        MonoCatNode::CatCompose {
            outer: ordinary,
            inner: leaf,
        },
    );
    let first_root = node(
        &mut graph,
        MonoCatNode::CatFanout {
            left: select,
            right: shared,
        },
    );
    let second_root = node(
        &mut graph,
        MonoCatNode::CatFanout {
            left: shared,
            right: shared,
        },
    );
    let helper_root = node(
        &mut graph,
        MonoCatNode::CatCompose {
            outer: current,
            inner: call,
        },
    );
    let mut module = MonoCatModule::new(graph);
    assert_eq!(
        add_definition(&mut module, "helper", DefinitionKind::Closure, helper_root),
        helper
    );
    let first = add_definition(&mut module, "first", DefinitionKind::Function, first_root);
    let second = add_definition(&mut module, "second", DefinitionKind::Function, second_root);
    Mixed {
        module,
        helper,
        first,
        second,
    }
}

/// R (N8 shape): a chain of seventy Compose nodes over a three-way Select, so
/// max_depth = 71 and the deepest parent has three children.
fn deep() -> (MonoCatModule, DefId) {
    let mut graph = MonoCatGraph::new();
    let leaf = node(&mut graph, MonoCatNode::CatIdentity);
    let mut top = node(
        &mut graph,
        MonoCatNode::CatSelect {
            cond: leaf,
            then_branch: leaf,
            else_branch: leaf,
        },
    );
    for _ in 0..70 {
        top = node(
            &mut graph,
            MonoCatNode::CatCompose {
                outer: top,
                inner: leaf,
            },
        );
    }
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, "deep", DefinitionKind::Function, top);
    (module, owner)
}

/// R: sixteen Fanout levels over one shared Identity, 2^17 - 1 = 131,071
/// path occurrences from 17 nodes, to reach the census occurrence threshold.
fn doubling() -> (MonoCatModule, DefId) {
    let mut graph = MonoCatGraph::new();
    let mut top = node(&mut graph, MonoCatNode::CatIdentity);
    for _ in 0..16 {
        top = node(
            &mut graph,
            MonoCatNode::CatFanout {
                left: top,
                right: top,
            },
        );
    }
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, "doubling", DefinitionKind::Function, top);
    (module, owner)
}

/// R: one owner whose root is a Fanout of two distinct Identity leaves.
fn pair() -> (MonoCatModule, DefId, [MonoCatId; 2]) {
    let mut graph = MonoCatGraph::new();
    let left = node(&mut graph, MonoCatNode::CatIdentity);
    let right = node(&mut graph, MonoCatNode::CatIdentity);
    let root = node(&mut graph, MonoCatNode::CatFanout { left, right });
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, "pair", DefinitionKind::Function, root);
    (module, owner, [left, right])
}

// ---------------------------------------------------------------------------
// Population, order and tallies
// ---------------------------------------------------------------------------

#[test]
fn c4s3_child_count_matches_visit_children_for_every_variant() {
    let a = MonoCatId::new(1);
    let b = MonoCatId::new(2);
    let c = MonoCatId::new(3);
    let d = DefId::new(0);
    let values = [
        MonoCatNode::CatIdentity,
        MonoCatNode::CatCompose { outer: a, inner: b },
        MonoCatNode::CatFanout { left: a, right: b },
        MonoCatNode::CatFst,
        MonoCatNode::CatSnd,
        MonoCatNode::CatUnit,
        MonoCatNode::CatInl,
        MonoCatNode::CatInr,
        MonoCatNode::CatCase { left: a, right: b },
        MonoCatNode::CatSelect {
            cond: a,
            then_branch: b,
            else_branch: c,
        },
        MonoCatNode::CatIf {
            cond: a,
            then_branch: b,
            else_branch: c,
        },
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::OptionMap,
            arity: 2,
        },
        MonoCatNode::CatEvidenceOperation {
            evidence: EvidenceId::new(0),
            operation: 0,
        },
        MonoCatNode::CatConstant("1".into()),
        MonoCatNode::CatCurry {
            func: d,
            captures: smallvec![BoundId::new(0)],
        },
        MonoCatNode::CatUncurry { func: d },
        MonoCatNode::CatEval {
            closure: a,
            arguments: smallvec![],
        },
        MonoCatNode::CatEval {
            closure: a,
            arguments: smallvec![b],
        },
        MonoCatNode::CatEval {
            closure: a,
            arguments: smallvec![b, c, a],
        },
        MonoCatNode::CatApplyStatic { callee: d, args: a },
        MonoCatNode::CatFix { func: d },
        MonoCatNode::CatCurrentClosure,
        MonoCatNode::CatTailRec { func: d },
        MonoCatNode::CatIterate {
            step: a,
            capture_components: 1,
        },
        MonoCatNode::CatCaptureAccess {
            env: a,
            capture_index: 0,
        },
        MonoCatNode::Drop {
            value: a,
            cascade: None,
        },
        MonoCatNode::Drop {
            value: a,
            cascade: Some(b),
        },
        MonoCatNode::RcInc {
            value: a,
            cascade: None,
        },
        MonoCatNode::RcInc {
            value: a,
            cascade: Some(b),
        },
        MonoCatNode::Metadata {
            target: a,
            key: "k".into(),
            value: "v".into(),
        },
    ];
    for value in &values {
        let mut visited = Vec::new();
        value.visit_children(|child| visited.push(child));
        assert_eq!(child_count(value), Ok(visited.len()), "{value:?}");
        for (ordinal, child) in visited.iter().enumerate() {
            assert_eq!(nth_child(value, ordinal), Some(*child), "{value:?}");
        }
        assert_eq!(nth_child(value, visited.len()), None, "{value:?}");
    }
}

#[test]
fn c4s3_mixed_fixture_enumerator_matches_hand_derivation() {
    let f = mixed();
    let m = &f.module;
    let per_owner = |owner| tallies(m, &expected_visits(m, &[owner], false));
    // Hand-derived per owner: (O, Z, max depth, direct, iterate, CC, S).
    let expected = [
        (f.helper, (4, 4, 2, 1, 0, 1, 8)),
        (f.first, (15, 34, 4, 2, 1, 1, 46)),
        (f.second, (11, 22, 3, 0, 0, 0, 30)),
    ];
    for (owner, (o, z, depth, direct, iterate, current, s)) in expected {
        assert_eq!(
            per_owner(owner),
            Tallies {
                occurrences: o,
                path_elements: z,
                maximum_depth: depth,
                direct_calls: direct,
                iterations: iterate,
                current_closures: current,
                child_work: s,
            },
            "{owner:?}"
        );
    }
    let first_forward: Vec<Vec<u16>> = expected_visits(m, &[f.first], false)
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    let literal: Vec<Vec<u16>> = vec![
        vec![],
        vec![0],
        vec![0, 0],
        vec![0, 1],
        vec![0, 1, 0],
        vec![0, 2],
        vec![0, 2, 0],
        vec![0, 2, 1],
        vec![0, 2, 2],
        vec![0, 2, 2, 0],
        vec![1],
        vec![1, 0],
        vec![1, 0, 0],
        vec![1, 0, 1],
        vec![1, 1],
    ];
    assert_eq!(first_forward, literal);
    let first_reverse: Vec<Vec<u16>> = expected_visits(m, &[f.first], true)
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    let literal: Vec<Vec<u16>> = vec![
        vec![],
        vec![1],
        vec![1, 1],
        vec![1, 0],
        vec![1, 0, 1],
        vec![1, 0, 0],
        vec![0],
        vec![0, 2],
        vec![0, 2, 2],
        vec![0, 2, 2, 0],
        vec![0, 2, 1],
        vec![0, 2, 0],
        vec![0, 1],
        vec![0, 1, 0],
        vec![0, 0],
    ];
    assert_eq!(first_reverse, literal);
}

#[test]
fn c4s3_full_scan_population_order_and_debits_match_the_account() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    for reverse in [false, true] {
        let owners = in_order(&all, reverse);
        let expected = expected_visits(m, &owners, reverse);
        let t = tallies(m, &expected);
        assert_eq!(
            (
                t.occurrences,
                t.path_elements,
                t.maximum_depth,
                t.child_work
            ),
            (30, 60, 4, 84)
        );
        assert_eq!(
            (t.direct_calls, t.iterations, t.current_closures),
            (3, 1, 2)
        );
        let totals = totals_from(t, 1);
        let planned = plan(m, &owners, reverse, Some(6));
        // W_full = 8 + 12D + 39 O_tot + S_all, RecordVisit O_tot (R1A section 2).
        assert_eq!(
            operation_sum(&planned_debits(&planned)),
            8 + 12 * 3 + 39 * 30 + 84
        );
        assert_eq!(operation_sum(&planned_debits(&planned)), 1298);
        assert_eq!(record_visits(&planned_debits(&planned)), 30);
        let (observer, trace) = ledger(None);
        let (visits, result) = run(m, &observer, Some(&totals), &owners, reverse, false);
        assert_eq!(result, Ok(()));
        assert_eq!(visits, expected, "reverse={reverse}");
        let t = trace.borrow();
        assert_eq!(t.debits, planned_debits(&planned), "reverse={reverse}");
        assert_eq!(t.after_refusal, 0);
    }
}

#[test]
fn c4s3_unchecked_scan_keeps_population_and_omits_capacity_and_reconciliation() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    for reverse in [false, true] {
        let owners = in_order(&all, reverse);
        let planned = plan(m, &owners, reverse, None);
        // Without totals: 12D + 39 O_tot + S_all, no Operation 2 and no 6.
        assert_eq!(
            operation_sum(&planned_debits(&planned)),
            12 * 3 + 39 * 30 + 84
        );
        let (observer, trace) = ledger(None);
        let (visits, result) = run(m, &observer, None, &owners, reverse, false);
        assert_eq!(result, Ok(()));
        assert_eq!(visits, expected_visits(m, &owners, reverse));
        assert_eq!(trace.borrow().debits, planned_debits(&planned));
    }
}

#[test]
fn c4s3_helper_scan_debits_and_w_cc_reconciliation() {
    let f = mixed();
    let m = &f.module;
    let genuine = totals_from(
        tallies(
            m,
            &expected_visits(m, &[f.helper, f.first, f.second], false),
        ),
        1,
    );
    for reverse in [false, true] {
        let planned = plan(m, &[f.helper], reverse, Some(1));
        // W_B = 3 + 12 D_R + 39 O_R + S_R with R = {helper}: 3 + 12 + 156 + 8.
        assert_eq!(operation_sum(&planned_debits(&planned)), 179);
        assert_eq!(record_visits(&planned_debits(&planned)), 4);
        let (observer, trace) = ledger(None);
        let (visits, result) = run(m, &observer, Some(&genuine), &[f.helper], reverse, true);
        assert_eq!(result, Ok(()));
        assert_eq!(visits, expected_visits(m, &[f.helper], reverse));
        assert_eq!(trace.borrow().debits, planned_debits(&planned));
        for work in [0, 2] {
            let tampered = ScanTotals {
                current_closure_work: work,
                ..genuine
            };
            let (_, result) = run(
                m,
                &AuthorityObservationV1::disabled(),
                Some(&tampered),
                &[f.helper],
                reverse,
                true,
            );
            assert_eq!(result, reconcile(ScanField::CurrentClosureWork));
        }
    }
}

#[test]
fn c4s3_empty_module_scans_nothing_and_reconciles_zero() {
    let module = MonoCatModule::new(MonoCatGraph::new());
    let zero = ScanTotals {
        occurrences: 0,
        path_elements: 0,
        maximum_depth: 0,
        direct_calls: 0,
        iterations: 0,
        current_closures: 0,
        current_closure_work: 0,
    };
    let (observer, trace) = ledger(None);
    let (visits, result) = run(&module, &observer, Some(&zero), &[], false, false);
    assert_eq!(result, Ok(()));
    assert!(visits.is_empty());
    let operation = AuthorityWorkV1::Operation;
    assert_eq!(trace.borrow().debits, vec![(operation, 2), (operation, 6)]);
    let (observer, trace) = ledger(None);
    let (_, result) = run(&module, &observer, None, &[], false, false);
    assert_eq!(result, Ok(()));
    assert!(trace.borrow().debits.is_empty());
}

#[test]
fn c4s3_deep_fanout_chain_keeps_reserved_capacity() {
    let (module, owner) = deep();
    let expected = expected_visits(&module, &[owner], false);
    let t = tallies(&module, &expected);
    // Hand-derived: 4 + 2 * 70 occurrences, depth 71, S = 12 + 70 * 6,
    // Z = 3 + sum over i = 1..70 of (2i + 3).
    assert_eq!(
        (
            t.occurrences,
            t.maximum_depth,
            t.child_work,
            t.path_elements
        ),
        (144, 71, 432, 5183)
    );
    assert_eq!(8 + 12 + 39 * 144 + 432, 6068);
    let totals = totals_from(t, 0);
    for reverse in [false, true] {
        let order = if reverse {
            TraversalOrder::Reverse
        } else {
            TraversalOrder::Forward
        };
        let (observer, trace) = ledger(None);
        let mut scan = SourceScan::new(&module, &observer, Some(&totals), order).unwrap();
        let reserved = (scan.stack.capacity(), scan.path.capacity());
        assert!(reserved.0 >= 72 && reserved.1 >= 71, "{reserved:?}");
        let mut visits = Vec::new();
        let mut deepest = 0usize;
        scan.owner(owner, |visit| -> Result<(), ScanFailure> {
            deepest = deepest.max(visit.path.len());
            visits.push((visit.owner, visit.path.to_vec(), visit.node));
            Ok(())
        })
        .unwrap();
        scan.reconcile_full().unwrap();
        // No growth past the run's one reservation (bounded storage).
        assert_eq!((scan.stack.capacity(), scan.path.capacity()), reserved);
        assert_eq!(deepest, 71);
        assert_eq!(visits, expected_visits(&module, &[owner], reverse));
        assert_eq!(operation_sum(&trace.borrow().debits), 6068);
    }
}

// ---------------------------------------------------------------------------
// Guards and reconciliation (R1 T1 matrix cells at the scanner)
// ---------------------------------------------------------------------------

#[test]
fn c4s3_full_scan_guards_refuse_before_the_effect() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    let genuine = totals_from(tallies(m, &expected_visits(m, &all, false)), 1);
    for reverse in [false, true] {
        let owners = in_order(&all, reverse);
        // O_tot - 1: refusal at the thirtieth visit, after its prepaid debits
        // and before its tallies or consumer dispatch.
        let tampered = ScanTotals {
            occurrences: 29,
            ..genuine
        };
        let (observer, trace) = ledger(None);
        let (visits, result) = run(m, &observer, Some(&tampered), &owners, reverse, false);
        assert_eq!(result, guard(ScanField::Occurrences));
        assert_eq!(visits.len(), 29);
        assert_eq!(record_visits(&trace.borrow().debits), 30);
        assert_eq!(trace.borrow().after_refusal, 0);
        // max_depth - 1: refusal before the first push to depth 4, at
        // first's [0, 2, 2, 0]; 13 visits forward (4 + 9), 20 in reverse
        // (11 + 9).
        let tampered = ScanTotals {
            maximum_depth: 3,
            ..genuine
        };
        let (visits, result) = run(
            m,
            &AuthorityObservationV1::disabled(),
            Some(&tampered),
            &owners,
            reverse,
            false,
        );
        assert_eq!(result, guard(ScanField::MaximumDepth));
        assert_eq!(visits.len(), if reverse { 20 } else { 13 });
        assert!(visits.iter().all(|(_, path, _)| path.len() <= 3));
    }
}

#[test]
fn c4s3_full_scan_reconciliation_names_each_field() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    let genuine = totals_from(tallies(m, &expected_visits(m, &all, false)), 1);
    let cells: [(ScanField, i64); 10] = [
        (ScanField::Occurrences, 1),
        (ScanField::PathElements, 1),
        (ScanField::PathElements, -1),
        (ScanField::MaximumDepth, 1),
        (ScanField::DirectCalls, 1),
        (ScanField::DirectCalls, -1),
        (ScanField::Iterations, 1),
        (ScanField::Iterations, -1),
        (ScanField::CurrentClosures, 1),
        (ScanField::CurrentClosures, -1),
    ];
    for reverse in [false, true] {
        let owners = in_order(&all, reverse);
        for (field, delta) in cells {
            let mut tampered = genuine;
            let slot = match field {
                ScanField::Occurrences => &mut tampered.occurrences,
                ScanField::PathElements => &mut tampered.path_elements,
                ScanField::MaximumDepth => &mut tampered.maximum_depth,
                ScanField::DirectCalls => &mut tampered.direct_calls,
                ScanField::Iterations => &mut tampered.iterations,
                ScanField::CurrentClosures => &mut tampered.current_closures,
                _ => unreachable!(),
            };
            *slot = slot.checked_add_signed(delta as isize).unwrap();
            let (visits, result) = run(
                m,
                &AuthorityObservationV1::disabled(),
                Some(&tampered),
                &owners,
                reverse,
                false,
            );
            assert_eq!(result, reconcile(field), "{field:?} {delta}");
            assert_eq!(visits.len(), 30, "the whole scan ran before the refusal");
        }
        // W_cc is not a full-scan field: no refusal either way.
        for work in [0, 2] {
            let tampered = ScanTotals {
                current_closure_work: work,
                ..genuine
            };
            let (_, result) = run(
                m,
                &AuthorityObservationV1::disabled(),
                Some(&tampered),
                &owners,
                reverse,
                false,
            );
            assert_eq!(result, Ok(()));
        }
    }
}

#[test]
fn c4s3_helper_scan_cells_depend_on_o_r_and_the_helpers_depth() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    let genuine = totals_from(tallies(m, &expected_visits(m, &all, false)), 1);
    let off = AuthorityObservationV1::disabled();
    for reverse in [false, true] {
        // R = {helper}: O_R = 4 < O_tot = 30 and the helper's depth is 2 < 4.
        for tampered in [
            ScanTotals {
                occurrences: 29,
                ..genuine
            },
            ScanTotals {
                occurrences: 31,
                ..genuine
            },
            ScanTotals {
                maximum_depth: 3,
                ..genuine
            },
            ScanTotals {
                maximum_depth: 5,
                ..genuine
            },
            ScanTotals {
                path_elements: 59,
                ..genuine
            },
            ScanTotals {
                direct_calls: 2,
                ..genuine
            },
            ScanTotals {
                iterations: 0,
                ..genuine
            },
            ScanTotals {
                current_closures: 3,
                ..genuine
            },
        ] {
            let (visits, result) = run(m, &off, Some(&tampered), &[f.helper], reverse, true);
            assert_eq!(result, Ok(()), "{tampered:?}");
            assert_eq!(visits.len(), 4);
        }
        // R = all owners, so O_R = O_tot and R reaches max_depth; W_cc here
        // is every CurrentClosure occurrence (2).
        let everything = in_order(&all, reverse);
        let full_r = ScanTotals {
            current_closure_work: 2,
            ..genuine
        };
        let (_, result) = run(m, &off, Some(&full_r), &everything, reverse, true);
        assert_eq!(result, Ok(()));
        let (_, result) = run(
            m,
            &off,
            Some(&ScanTotals {
                occurrences: 29,
                ..full_r
            }),
            &everything,
            reverse,
            true,
        );
        assert_eq!(result, guard(ScanField::Occurrences));
        let (_, result) = run(
            m,
            &off,
            Some(&ScanTotals {
                maximum_depth: 3,
                ..full_r
            }),
            &everything,
            reverse,
            true,
        );
        assert_eq!(result, guard(ScanField::MaximumDepth));
    }
}

#[test]
fn c4s3_unchecked_scan_keeps_the_census_occurrence_threshold() {
    let (module, owner) = doubling();
    let mut seen = 0usize;
    let observer = AuthorityObservationV1::disabled();
    let mut scan = SourceScan::new(&module, &observer, None, TraversalOrder::Forward).unwrap();
    let result = scan.owner(owner, |_| -> Result<(), ScanFailure> {
        seen += 1;
        Ok(())
    });
    assert_eq!(
        result,
        Err(ScanFailure::Limit {
            resource: "C4-S3 source scan occurrences",
            limit: 65_536,
        })
    );
    assert_eq!(seen, 65_536, "the 65,537th visit refuses before dispatch");
    assert_eq!(
        I1Error::from(ScanFailure::Limit {
            resource: "C4-S3 source scan occurrences",
            limit: 65_536,
        }),
        I1Error::ResourceLimitExceeded {
            resource: "C4-S3 source scan occurrences",
            limit: 65_536,
        }
    );
}

#[test]
fn c4s3_missing_owner_is_a_structure_refusal_after_the_entry_debit() {
    let f = mixed();
    let (observer, trace) = ledger(None);
    let mut scan = SourceScan::new(&f.module, &observer, None, TraversalOrder::Forward).unwrap();
    let result = scan.owner(DefId::new(99), |_| -> Result<(), ScanFailure> { Ok(()) });
    assert_eq!(
        result,
        Err(ScanFailure::Mismatch {
            check: ScanCheck::Source,
            field: ScanField::Structure,
        })
    );
    assert_eq!(
        trace.borrow().debits,
        vec![(AuthorityWorkV1::Operation, 16)]
    );
}

// ---------------------------------------------------------------------------
// X1-X9 at the scanner: exact and one short at each debit family
// ---------------------------------------------------------------------------

fn find(planned: &[Planned], step: Step, owner: Option<DefId>, path: &[u16]) -> usize {
    planned
        .iter()
        .position(|p| p.step == step && p.owner == owner && p.path == path)
        .expect("planned debit present")
}

/// Exact passes with the complete planned schedule; one short at `index`
/// refuses that debit, keeps the earlier debits, makes no later attempt and
/// hands the consumer only the visits completed before the refusal.
fn exact_and_one_short(
    module: &MonoCatModule,
    totals: &ScanTotals,
    owners: &[DefId],
    reverse: bool,
    helpers: bool,
    planned: &[Planned],
    index: usize,
) {
    let (observer, trace) = ledger(None);
    let (visits, result) = run(module, &observer, Some(totals), owners, reverse, helpers);
    assert_eq!(result, Ok(()));
    assert_eq!(visits.len(), expected_visits(module, owners, reverse).len());
    assert_eq!(trace.borrow().debits, planned_debits(planned));
    let (observer, trace) = ledger(Some(index));
    let (visits, result) = run(module, &observer, Some(totals), owners, reverse, helpers);
    assert_eq!(
        result,
        Err(ScanFailure::Observed(I1Error::ObservationInterrupted))
    );
    let t = trace.borrow();
    assert_eq!(t.denied, Some((planned[index].work, planned[index].amount)));
    assert_eq!(t.debits, planned_debits(&planned[..index]));
    assert_eq!(t.after_refusal, 0);
    assert_eq!(
        visits.len(),
        planned[..index]
            .iter()
            .filter(|p| p.step == Step::Visit)
            .count()
    );
    assert_eq!(
        visits,
        expected_visits(module, owners, reverse)[..visits.len()].to_vec()
    );
}

#[test]
fn c4s3_x1_to_x8_full_scan_families_exact_and_one_short() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    let genuine = totals_from(tallies(m, &expected_visits(m, &all, false)), 1);
    for reverse in [false, true] {
        let owners = in_order(&all, reverse);
        let planned = plan(m, &owners, reverse, Some(6));
        let first = Some(f.first);
        let cases = [
            ("X1 capacity", find(&planned, Step::Capacity, None, &[]), 2),
            (
                "X2 owner entry",
                find(&planned, Step::Entry, first, &[]),
                16,
            ),
            (
                "X3 visit record",
                find(&planned, Step::Record, first, &[0, 2]),
                1,
            ),
            (
                "X4 visit work",
                find(&planned, Step::Visit, first, &[0, 2]),
                32,
            ),
            // Parent [0, 2] is the direct Eval with three children: the
            // admitted comparison 1, then the lookup c = 3 (R1, C-S3-1).
            (
                "X5 next-child test",
                find(&planned, Step::NextTest, first, &[0, 2, 1]),
                1,
            ),
            (
                "X5 child lookup",
                find(&planned, Step::Lookup, first, &[0, 2, 1]),
                3,
            ),
            ("X6 push", find(&planned, Step::Push, first, &[0, 2, 1]), 4),
            (
                "X7 exhausted test",
                find(&planned, Step::ExhaustedTest, first, &[0, 2, 1]),
                1,
            ),
            (
                "X7 leaf pop",
                find(&planned, Step::Pop, first, &[0, 2, 1]),
                2,
            ),
            (
                "X8 full reconciliation",
                find(&planned, Step::Close, None, &[]),
                6,
            ),
        ];
        for (name, index, amount) in cases {
            assert_eq!(planned[index].amount, amount, "{name}");
            exact_and_one_short(m, &genuine, &owners, reverse, false, &planned, index);
        }
    }
}

#[test]
fn c4s3_x9_helper_reconciliation_exact_and_one_short() {
    let f = mixed();
    let m = &f.module;
    let all = [f.helper, f.first, f.second];
    let genuine = totals_from(tallies(m, &expected_visits(m, &all, false)), 1);
    for reverse in [false, true] {
        let planned = plan(m, &[f.helper], reverse, Some(1));
        let index = find(&planned, Step::Close, None, &[]);
        assert_eq!(planned[index].amount, 1);
        exact_and_one_short(m, &genuine, &[f.helper], reverse, true, &planned, index);
    }
}

#[test]
fn c4s3_x5_deep_parent_with_three_children_exact_and_one_short() {
    let (module, owner) = deep();
    let totals = totals_from(
        tallies(&module, &expected_visits(&module, &[owner], false)),
        0,
    );
    for reverse in [false, true] {
        let planned = plan(&module, &[owner], reverse, Some(6));
        // The Select at depth 70 has three children; its middle child's
        // admitted comparison (1) and lookup (c = 3).
        let mut path = vec![0u16; 70];
        path.push(1);
        let test = find(&planned, Step::NextTest, Some(owner), &path);
        assert_eq!(planned[test].amount, 1);
        exact_and_one_short(&module, &totals, &[owner], reverse, false, &planned, test);
        let index = find(&planned, Step::Lookup, Some(owner), &path);
        assert_eq!(index, test + 1);
        assert_eq!(planned[index].amount, 3);
        exact_and_one_short(&module, &totals, &[owner], reverse, false, &planned, index);
    }
}

// ---------------------------------------------------------------------------
// Site rule and source captures (X10, X11 core)
// ---------------------------------------------------------------------------

struct Sites {
    module: MonoCatModule,
    owner: DefId,
    helper: DefId,
    unprotocolled: DefId,
    protocol: CallableEntrySignatureId,
    curry: MonoCatId,
    fix: MonoCatId,
    uncurry: MonoCatId,
    constant: MonoCatId,
    via_initializer: MonoCatId,
    plain: MonoCatId,
    current: MonoCatId,
    identity: MonoCatId,
    mismatched: MonoCatId,
    missing: MonoCatId,
    broken: MonoCatId,
}

fn sites() -> Sites {
    let helper = DefId::new(0);
    let unprotocolled = DefId::new(1);
    let initializer = DefId::new(2);
    let broken_initializer = DefId::new(3);
    let mut graph = MonoCatGraph::new();
    let identity = node(&mut graph, MonoCatNode::CatIdentity);
    let curry = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![],
        },
    );
    let fix = node(&mut graph, MonoCatNode::CatFix { func: helper });
    let uncurry = node(&mut graph, MonoCatNode::CatUncurry { func: helper });
    let constant = node(&mut graph, MonoCatNode::CatConstant("helper".into()));
    let via_initializer = node(&mut graph, MonoCatNode::CatConstant("initializer".into()));
    let plain = node(&mut graph, MonoCatNode::CatConstant("1".into()));
    let current = node(&mut graph, MonoCatNode::CatCurrentClosure);
    let mismatched = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![],
        },
    );
    let missing = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: unprotocolled,
            captures: smallvec![],
        },
    );
    let broken = node(&mut graph, MonoCatNode::CatConstant("broken".into()));
    let initializer_root = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![],
        },
    );
    let mut module = MonoCatModule::new(graph);
    assert_eq!(
        add_definition(&mut module, "helper", DefinitionKind::Function, identity),
        helper
    );
    assert_eq!(
        add_definition(
            &mut module,
            "unprotocolled",
            DefinitionKind::Function,
            identity
        ),
        unprotocolled
    );
    assert_eq!(
        add_definition(
            &mut module,
            "initializer",
            DefinitionKind::GlobalInitializer,
            initializer_root
        ),
        initializer
    );
    assert_eq!(
        add_definition(
            &mut module,
            "broken initializer",
            DefinitionKind::GlobalInitializer,
            identity
        ),
        broken_initializer
    );
    let owner = add_definition(&mut module, "owner", DefinitionKind::Function, identity);
    let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
    let flag = module
        .callable_signatures
        .objects
        .push(SemanticObject::Bool);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    let other = module.callable_signatures.declare(CallableEntrySignature {
        domain: flag,
        codomain: flag,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    assert_ne!(protocol, other);
    module.callable_signatures.by_definition[helper] = Some(protocol);
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    let other_callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(other));
    module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
        source: scalar,
        target: callable,
    });
    module.node_semantic_signatures[mismatched] = Some(SemanticMorphismSignature {
        source: scalar,
        target: other_callable,
    });
    module.static_definition_targets[constant] = Some(helper);
    module.static_definition_targets[via_initializer] = Some(initializer);
    module.static_definition_targets[broken] = Some(broken_initializer);
    Sites {
        module,
        owner,
        helper,
        unprotocolled,
        protocol,
        curry,
        fix,
        uncurry,
        constant,
        via_initializer,
        plain,
        current,
        identity,
        mismatched,
        missing,
        broken,
    }
}

#[test]
fn c4s3_site_rule_classifies_resolves_and_prices_only_sites() {
    let s = sites();
    let m = &s.module;
    let site = |kind| {
        Ok(Some(SourceSite {
            helper: s.helper,
            kind,
            protocol: s.protocol,
        }))
    };
    let cases: [(MonoCatId, Result<Option<SourceSite>, I1Error>, usize); 11] = [
        (s.curry, site(CallableConstructionKind::Curry), 40),
        (s.fix, site(CallableConstructionKind::Fix), 40),
        (s.uncurry, site(CallableConstructionKind::Uncurry), 40),
        (
            s.constant,
            site(CallableConstructionKind::StaticDefinitionReference),
            40,
        ),
        (
            s.via_initializer,
            site(CallableConstructionKind::StaticDefinitionReference),
            40,
        ),
        (s.plain, Ok(None), 0),
        (s.current, Ok(None), 0),
        (s.identity, Ok(None), 0),
        (
            s.mismatched,
            Err(I1Error::InvalidSourceConstructionSite),
            40,
        ),
        (
            s.missing,
            Err(I1Error::MissingDefinitionProtocol(s.unprotocolled)),
            40,
        ),
        (s.broken, Err(I1Error::InvalidSourceConstructionSite), 40),
    ];
    for (value, expected, work) in cases {
        let (observer, trace) = ledger(None);
        let actual = noncurrent_site(m, s.owner, value, &m.graph.nodes[value], &observer);
        assert_eq!(actual, expected, "{value:?}");
        let expected_debits = if work == 0 {
            Vec::new()
        } else {
            vec![(AuthorityWorkV1::Operation, work)]
        };
        assert_eq!(trace.borrow().debits, expected_debits, "{value:?}");
    }
    // X10 core: one short at the Operation 40 refuses before any read.
    let (observer, trace) = ledger(Some(0));
    assert_eq!(
        noncurrent_site(m, s.owner, s.curry, &m.graph.nodes[s.curry], &observer),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(
        trace.borrow().denied,
        Some((AuthorityWorkV1::Operation, 40))
    );
    assert_eq!(trace.borrow().after_refusal, 0);
}

struct Captures {
    module: MonoCatModule,
    owner: DefId,
    site: MonoCatId,
    repeated: MonoCatId,
    missing: MonoCatId,
    identity: MonoCatId,
    binders: [BoundId; 3],
}

/// R (N11 shape): a two-binder Curry with both authorities, a repeated-binder
/// twin and a missing-authority twin. Four authority entries in all.
fn captures() -> Captures {
    let helper = DefId::new(0);
    let binders = [BoundId::new(0), BoundId::new(1), BoundId::new(2)];
    let mut graph = MonoCatGraph::new();
    let identity = node(&mut graph, MonoCatNode::CatIdentity);
    let site = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![binders[0], binders[1]],
        },
    );
    let repeated = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![binders[0], binders[0]],
        },
    );
    let missing = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec![binders[0], binders[2]],
        },
    );
    let mut module = MonoCatModule::new(graph);
    assert_eq!(
        add_definition(&mut module, "helper", DefinitionKind::Closure, identity),
        helper
    );
    let owner = add_definition(&mut module, "owner", DefinitionKind::Function, identity);
    module.capture_source_authorities.insert(
        (site, binders[0]),
        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
    );
    module.capture_source_authorities.insert(
        (site, binders[1]),
        CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal: 0 },
    );
    module.capture_source_authorities.insert(
        (repeated, binders[0]),
        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
    );
    module.capture_source_authorities.insert(
        (missing, binders[0]),
        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
    );
    Captures {
        module,
        owner,
        site,
        repeated,
        missing,
        identity,
        binders,
    }
}

#[test]
fn c4s3_source_captures_price_each_binder_and_refuse_defects() {
    let c = captures();
    let m = &c.module;
    assert_eq!(m.capture_source_authorities.len(), 4);
    let operation = AuthorityWorkV1::Operation;
    // Binder i costs 8 + i + |capture_source_authorities| = 12, then 13.
    let (observer, trace) = ledger(None);
    let paths = source_captures(m, c.owner, c.site, &observer).unwrap();
    assert_eq!(
        trace.borrow().debits,
        vec![(operation, 12), (operation, 13)]
    );
    assert_eq!(paths.len(), 2);
    for (path, binder) in paths.iter().zip([c.binders[0], c.binders[1]]) {
        assert_eq!(path.owner_definition, c.owner);
        assert_eq!(path.source_binder, binder);
        assert!(path.projections.is_empty());
        assert_eq!(path.mode, CaptureModeRequirement::ByValue);
    }
    assert!(matches!(
        paths[0].source,
        CaptureSource::LocalLexicalBinder { lexical_ordinal: 0 }
    ));
    assert!(matches!(
        paths[1].source,
        CaptureSource::CurrentEnvironmentSlot { capture_ordinal: 0 }
    ));
    for twin in [c.repeated, c.missing] {
        let (observer, trace) = ledger(None);
        assert_eq!(
            source_captures(m, c.owner, twin, &observer),
            Err(I1Error::InvalidSourceCapture)
        );
        assert_eq!(
            trace.borrow().debits,
            vec![(operation, 12), (operation, 13)]
        );
    }
    let (observer, trace) = ledger(None);
    assert_eq!(
        source_captures(m, c.owner, c.identity, &observer),
        Err(I1Error::InvalidSourceConstructionSite)
    );
    assert!(trace.borrow().debits.is_empty());
    // X11 core: one short at binder i = 1 refuses before its lookup.
    let (observer, trace) = ledger(Some(1));
    assert_eq!(
        source_captures(m, c.owner, c.site, &observer),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(trace.borrow().debits, vec![(operation, 12)]);
    assert_eq!(trace.borrow().denied, Some((operation, 13)));
    assert_eq!(trace.borrow().after_refusal, 0);
}

// ---------------------------------------------------------------------------
// The test hooks used by the owning O2, T1 and O4 controls
// ---------------------------------------------------------------------------

#[test]
fn c4s3_hooks_alias_skip_and_totals_touch_only_their_checked_run() {
    let (module, owner, [left, right]) = pair();
    let genuine = totals_from(
        tallies(&module, &expected_visits(&module, &[owner], false)),
        0,
    );
    assert_eq!(
        (
            genuine.occurrences,
            genuine.path_elements,
            genuine.maximum_depth
        ),
        (3, 2, 1)
    );
    let off = AuthorityObservationV1::disabled();
    let root = module.definitions[owner].root;
    {
        // Alias: child 0 visited twice in place of child 1; equal tallies.
        let _guard = hook(Some(Hook::Alias {
            run: 0,
            owner,
            parent: root,
            instead: 1,
            with: 0,
        }));
        let (visits, result) = run(&module, &off, Some(&genuine), &[owner], false, false);
        assert_eq!(result, Ok(()));
        assert_eq!(
            visits,
            vec![
                (owner, vec![], root),
                (owner, vec![0], left),
                (owner, vec![0], left),
            ]
        );
    }
    for reverse in [false, true] {
        // Skip: the second child step is omitted once (child 1 forward,
        // child 0 in reverse); the full reconciliation sees O short.
        let _guard = hook(Some(Hook::Skip {
            run: 0,
            owner,
            parent: root,
            step: 1,
        }));
        let (visits, result) = run(&module, &off, Some(&genuine), &[owner], reverse, false);
        assert_eq!(result, reconcile(ScanField::Occurrences));
        let kept = if reverse {
            (owner, vec![1], right)
        } else {
            (owner, vec![0], left)
        };
        assert_eq!(visits, vec![(owner, vec![], root), kept]);
    }
    {
        // Totals: only checked run 1 sees O + 1; an unchecked run between
        // takes no index.
        let _guard = hook(Some(Hook::Totals {
            run: 1,
            field: ScanField::Occurrences,
            delta: 1,
        }));
        let (_, first) = run(&module, &off, Some(&genuine), &[owner], false, false);
        let (_, unchecked) = run(&module, &off, None, &[owner], false, false);
        let (visits, second) = run(&module, &off, Some(&genuine), &[owner], false, false);
        assert_eq!(first, Ok(()));
        assert_eq!(unchecked, Ok(()));
        assert_eq!(second, reconcile(ScanField::Occurrences));
        assert_eq!(
            visits,
            vec![
                (owner, vec![], root),
                (owner, vec![0], left),
                (owner, vec![1], right),
            ]
        );
        assert_eq!((hooks::runs(), hooks::checked_runs()), (3, 2));
    }
    assert_eq!((hooks::runs(), hooks::checked_runs()), (0, 0));
}

// ---------------------------------------------------------------------------
// R1: C-S3-1 and C-S3-2 budget-operand controls. Debits are unchanged; only
// the observer's budget differs between the exact and the one-short run.
// ---------------------------------------------------------------------------

/// A cumulative Operation budget: the request that would exceed `limit` is
/// refused (with that limit) and sticks; every admitted debit is recorded.
fn operation_budget(limit: usize) -> (AuthorityObservationV1, Rc<RefCell<Ledger>>) {
    let trace = Rc::new(RefCell::new(Ledger::default()));
    let sink = trace.clone();
    let attempts = trace.clone();
    let mut spent = 0usize;
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut t = sink.borrow_mut();
        if work == AuthorityWorkV1::Operation {
            if spent + amount > limit {
                t.denied = Some((work, amount));
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "C4-S3 R1 operation budget",
                    limit,
                });
            }
            spent += amount;
        }
        t.debits.push((work, amount));
        Ok(())
    })
    .with_charge_attempt(move |_, _, failed| {
        if failed {
            attempts.borrow_mut().after_refusal += 1;
        }
    });
    (observer, trace)
}

/// One real window at the `occurrence`-th (0-based) entry to the named
/// operation boundary: only requests inside it are bounded, by `limit`.
fn window_budget(
    name: &'static str,
    occurrence: usize,
    limit: usize,
) -> (AuthorityObservationV1, Rc<RefCell<Ledger>>) {
    let trace = Rc::new(RefCell::new(Ledger::default()));
    let sink = trace.clone();
    let attempts = trace.clone();
    let open = Rc::new(RefCell::new(None::<usize>));
    let charging = open.clone();
    let mut entries = 0usize;
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut t = sink.borrow_mut();
        if let Some(spent) = charging.borrow_mut().as_mut() {
            if *spent + amount > limit {
                t.denied = Some((work, amount));
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "C4-S3 R1 boundary window",
                    limit,
                });
            }
            *spent += amount;
        }
        t.debits.push((work, amount));
        Ok(())
    })
    .with_operation_boundary(move |label, after| {
        if label != name {
            return;
        }
        if !after {
            if entries == occurrence {
                *open.borrow_mut() = Some(0);
            }
            entries += 1;
        } else {
            *open.borrow_mut() = None;
        }
    })
    .with_charge_attempt(move |_, _, failed| {
        if failed {
            attempts.borrow_mut().after_refusal += 1;
        }
    });
    (observer, trace)
}

fn tapped(events: &[hooks::Event]) -> (usize, usize, usize) {
    let mut out = (0, 0, 0);
    for event in events {
        match event {
            hooks::Event::Predicate { .. } => out.0 += 1,
            hooks::Event::Pop { .. } => out.1 += 1,
            hooks::Event::CaptureList { .. } => out.2 += 1,
            _ => {}
        }
    }
    out
}

#[test]
fn c4s3_r1_predicate_admission_precedes_the_exhausted_child_test() {
    let (module, owner, [left, _]) = pair();
    let genuine = totals_from(
        tallies(&module, &expected_visits(&module, &[owner], false)),
        0,
    );
    let planned = plan(&module, &[owner], false, Some(6));
    // The independently priced schedule: capacity 2, entry 16, root visit,
    // then for [0]: test 1, lookup 2, push 4, visit; then [0]'s exhausted test.
    let index = find(&planned, Step::ExhaustedTest, Some(owner), &[0]);
    let prefix = operation_sum(&planned_debits(&planned[..index]));
    assert_eq!(prefix, 2 + 16 + 32 + 1 + 2 + 4 + 32);
    let predicates_before = planned[..index]
        .iter()
        .filter(|p| matches!(p.step, Step::NextTest | Step::ExhaustedTest))
        .count();
    assert_eq!(predicates_before, 1);
    for (limit, admitted) in [(prefix, false), (prefix + 1, true)] {
        let _guard = hook(None);
        hooks::record();
        let (observer, trace) = operation_budget(limit);
        let (visits, result) = run(&module, &observer, Some(&genuine), &[owner], false, false);
        assert_eq!(
            result,
            Err(ScanFailure::Observed(I1Error::ObservationInterrupted))
        );
        let (predicates, pops, _) = tapped(&hooks::events());
        let t = trace.borrow();
        assert_eq!(t.after_refusal, 0);
        assert_eq!(
            visits,
            vec![
                (owner, vec![], module.definitions[owner].root),
                (owner, vec![0], left)
            ]
        );
        if admitted {
            // Exact: the comparison ran; the pop's remainder 2 is refused, so
            // no frame was popped.
            assert_eq!(t.debits, planned_debits(&planned[..=index]));
            assert_eq!(t.denied, Some((AuthorityWorkV1::Operation, 2)));
            assert_eq!((predicates, pops), (predicates_before + 1, 0));
        } else {
            // One short: refused before the predicate; no comparison, no pop.
            assert_eq!(t.debits, planned_debits(&planned[..index]));
            assert_eq!(t.denied, Some((AuthorityWorkV1::Operation, 1)));
            assert_eq!((predicates, pops), (predicates_before, 0));
        }
    }
    // The same boundary as a named window (occurrence 1 of the predicate):
    // one short refuses there; exact admits the whole run.
    for (limit, complete) in [(0, false), (1, true)] {
        let _guard = hook(None);
        hooks::record();
        let (observer, trace) = window_budget("c4 scan predicate", predicates_before, limit);
        let (_, result) = run(&module, &observer, Some(&genuine), &[owner], false, false);
        let (predicates, pops, _) = tapped(&hooks::events());
        if complete {
            assert_eq!(result, Ok(()));
            assert_eq!(trace.borrow().debits, planned_debits(&planned));
            assert_eq!((predicates, pops), (5, 3));
        } else {
            assert_eq!(
                result,
                Err(ScanFailure::Observed(I1Error::ObservationInterrupted))
            );
            assert_eq!(trace.borrow().debits, planned_debits(&planned[..index]));
            assert_eq!((predicates, pops), (predicates_before, 0));
        }
    }
}

#[test]
fn c4s3_r1_capture_list_allocates_only_after_binder_zero_admission() {
    let c = captures();
    let m = &c.module;
    let operation = AuthorityWorkV1::Operation;
    // Binder zero's independently priced debit is 8 + 0 + 4 = 12, the first
    // request of the call; binder one's is 13.
    for (limit, admitted) in [(11, false), (12, true)] {
        let _guard = hook(None);
        hooks::record();
        let (observer, trace) = operation_budget(limit);
        assert_eq!(
            source_captures(m, c.owner, c.site, &observer),
            Err(I1Error::ObservationInterrupted)
        );
        let t = trace.borrow();
        let (_, _, lists) = tapped(&hooks::events());
        if admitted {
            assert_eq!(t.debits, vec![(operation, 12)]);
            assert_eq!(t.denied, Some((operation, 13)));
            assert_eq!(
                hooks::events(),
                vec![hooks::Event::CaptureList { binders: 2 }]
            );
        } else {
            assert!(t.debits.is_empty());
            assert_eq!(t.denied, Some((operation, 12)));
            assert_eq!(lists, 0, "no list before binder zero's admission");
        }
        assert_eq!(t.after_refusal, 0);
    }
    // The named window at binder zero: exact completes the list; one short
    // refuses before the allocation.
    for (limit, complete) in [(11, false), (12, true)] {
        let _guard = hook(None);
        hooks::record();
        let (observer, trace) = window_budget("c4 capture binder", 0, limit);
        let result = source_captures(m, c.owner, c.site, &observer);
        let (_, _, lists) = tapped(&hooks::events());
        if complete {
            assert_eq!(result.map(|paths| paths.len()), Ok(2));
            assert_eq!(
                trace.borrow().debits,
                vec![(operation, 12), (operation, 13)]
            );
            assert_eq!(lists, 1);
        } else {
            assert_eq!(result, Err(I1Error::ObservationInterrupted));
            assert!(trace.borrow().debits.is_empty());
            assert_eq!(lists, 0);
        }
    }
    // An empty Curry allocates nothing and pays nothing.
    let s = sites();
    let _guard = hook(None);
    hooks::record();
    let (observer, trace) = ledger(None);
    assert_eq!(
        source_captures(&s.module, s.owner, s.curry, &observer).map(|paths| paths.len()),
        Ok(0)
    );
    assert!(trace.borrow().debits.is_empty());
    assert!(hooks::events().is_empty());
}

/// R1 K3 (B-S3-3): on the N8 chain (max_depth 71 over a three-way Select),
/// each checked run's live logical window is exactly the capacity reserved
/// for it: max_depth + 1 frames and max_depth path ordinals, in both orders.
/// A run without totals has no run index and records no window. Logical
/// records only; no allocator claim.
#[test]
fn c4s3_r1_k3_scanner_window_equals_the_reserved_capacity() {
    let (module, owner) = deep();
    let genuine = totals_from(
        tallies(&module, &expected_visits(&module, &[owner], false)),
        0,
    );
    assert_eq!(genuine.maximum_depth, 71);
    let off = AuthorityObservationV1::disabled();
    let _guard = hook(None);
    for reverse in [false, true] {
        let (_, result) = run(&module, &off, Some(&genuine), &[owner], reverse, false);
        assert_eq!(result, Ok(()));
    }
    let (_, result) = run(&module, &off, None, &[owner], false, false);
    assert_eq!(result, Ok(()));
    assert_eq!(hooks::windows(), vec![(72, 71), (72, 71)]);
}
