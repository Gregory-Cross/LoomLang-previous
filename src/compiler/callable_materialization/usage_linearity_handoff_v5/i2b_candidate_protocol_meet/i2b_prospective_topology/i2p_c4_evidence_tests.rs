//! S4-EVID raw integrity controls, not textual admission or an erasure certificate.
//! No positive census is retained as an expectation for a mutated source.
use super::super as catalogue;
use super::super::super::super as dimensions;
use super::super::super::super::super as candidate;
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::AuthorityObservationFailureV1;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::I2paErrorV1;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention};
use crate::pcg::ids::EvidenceId;
use crate::pcg::module::MonoCatDefinition;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const ALLOWANCE: Allowance = Allowance {
    scratch_bytes: 8 * 1024 * 1024,
};
const PREFIX: usize = 64 + 56 + 3 + 12 + 16 + 1;
const LEAF_OPERATIONS: [usize; 12] = [64, 56, 3, 12, 16, 1, 193, 40, 8, 24, 128, 48];

// Fixed-size test state. It does not add a production scratch owner or meter.
// These are actual current-occurrence snapshots, not a second source walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Event {
    owner: DefId,
    node: MonoCatId,
    frontier: usize,
    scalars: [usize; 6],
    stamp: Option<usize>,
    ordinal: Option<usize>,
    site: Option<usize>,
    current_helper: Option<usize>,
    row: Option<u64>,
    constructions: usize,
    uses: usize,
    popped: bool,
    read: bool,
    checked: bool,
    protected: bool,
}

#[derive(Clone, Copy)]
struct Trace {
    enabled: bool,
    events: [Option<Event>; 32],
    len: usize,
    exits: usize,
    parts: usize,
}
impl Default for Trace {
    fn default() -> Self {
        Self {
            enabled: false,
            events: [None; 32],
            len: 0,
            exits: 0,
            parts: 0,
        }
    }
}
thread_local! { static TRACE: Cell<Trace> = Cell::new(Trace::default()); }

fn update(f: impl FnOnce(&mut Trace)) {
    TRACE.with(|slot| {
        let mut trace = slot.get();
        if trace.enabled {
            f(&mut trace);
            slot.set(trace);
        }
    });
}
fn start_trace() {
    TRACE.with(|slot| {
        assert!(!slot.get().enabled, "no nested trace controller");
        slot.set(Trace {
            enabled: true,
            ..Trace::default()
        });
    });
}
fn take_trace() -> Trace {
    TRACE.with(|slot| slot.replace(Trace::default()))
}

pub(super) struct ScanScope(bool);
pub(super) fn scan_scope() -> ScanScope {
    ScanScope(TRACE.with(|slot| slot.get().enabled))
}
impl Drop for ScanScope {
    fn drop(&mut self) {
        if self.0 {
            update(|trace| trace.exits += 1);
        }
    }
}
// Declared before scan's owned vectors, this token drops after their scope
// cleanup on refusal. It counts scan exits, not individual allocator frees.
#[allow(clippy::too_many_arguments)]
pub(super) fn begin_occurrence(
    owner: DefId,
    node: MonoCatId,
    frontier: usize,
    scalars: [usize; 6],
    stamps: &[usize],
    ordinals: &[usize],
    sites: &[usize],
    helpers: &[usize],
    definitions: &[DefinitionInput],
    constructions: usize,
    uses: usize,
) {
    update(|trace| {
        assert!(trace.len < trace.events.len(), "fixed trace capacity");
        trace.events[trace.len] = Some(Event {
            owner,
            node,
            frontier,
            scalars,
            stamp: stamps.get(node.index()).copied(),
            ordinal: ordinals.get(node.index()).copied(),
            site: sites.get(node.index()).copied(),
            current_helper: helpers.get(node.index()).copied(),
            row: definitions
                .get(owner.index())
                .map(|row| row.structural_occurrences),
            constructions,
            uses,
            popped: false,
            read: false,
            checked: false,
            protected: false,
        });
        trace.len += 1;
    });
}
pub(super) fn popped(frontier: usize, scalars: [usize; 6]) {
    update(|trace| {
        let event = trace.events[trace.len - 1].as_mut().unwrap();
        event.frontier = frontier;
        event.scalars = scalars;
        event.popped = true;
    });
}
pub(super) fn read_and_checked() {
    update(|trace| {
        let event = trace.events[trace.len - 1].as_mut().unwrap();
        event.read = true;
        event.checked = true;
    });
}
pub(super) fn protected(stamp: usize, ordinal: usize, site: usize, helper: usize, row: u64) {
    update(|trace| {
        let event = trace.events[trace.len - 1].as_mut().unwrap();
        event.stamp = Some(stamp);
        event.ordinal = Some(ordinal);
        event.site = Some(site);
        event.current_helper = Some(helper);
        event.row = Some(row);
        event.protected = true;
    });
}
pub(super) fn parts_returned() {
    update(|trace| trace.parts += 1);
}

// Controller memory is test-owned and bounded, outside the SC price account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Charge {
    kind: AuthorityWorkV1,
    amount: usize,
    accepted: bool,
}
struct Meter {
    operations: usize,
    visits: usize,
    op_cap: usize,
    visit_cap: usize,
    events: [Option<Charge>; 4096],
    len: usize,
}
fn meter(op_cap: usize, visit_cap: usize) -> (AuthorityObservationV1, Rc<RefCell<Meter>>) {
    let state = Rc::new(RefCell::new(Meter {
        operations: 0,
        visits: 0,
        op_cap,
        visit_cap,
        events: [None; 4096],
        len: 0,
    }));
    let shared = Rc::clone(&state);
    let observer = AuthorityObservationV1::new(move |kind, amount| {
        let mut state = shared.borrow_mut();
        let (spent, cap, resource) = match kind {
            AuthorityWorkV1::Operation => (state.operations, state.op_cap, "S4-EVID Operation"),
            AuthorityWorkV1::RecordVisit => (state.visits, state.visit_cap, "S4-EVID RecordVisit"),
            _ => (0, usize::MAX, "S4-EVID other coordinate"),
        };
        let next = spent.checked_add(amount).unwrap();
        let accepted = next <= cap;
        let index = state.len;
        assert!(index < state.events.len(), "fixed meter capacity");
        state.events[index] = Some(Charge {
            kind,
            amount,
            accepted,
        });
        state.len += 1;
        if !accepted {
            return Err(AuthorityObservationFailureV1::Limit {
                resource,
                limit: cap,
            });
        }
        match kind {
            AuthorityWorkV1::Operation => state.operations = next,
            AuthorityWorkV1::RecordVisit => state.visits = next,
            _ => {}
        }
        Ok(())
    });
    (observer, state)
}
struct OperationStream {
    events: [usize; 64],
    len: usize,
}
impl OperationStream {
    fn as_slice(&self) -> &[usize] {
        &self.events[..self.len]
    }
}
fn nonzero_operations(state: &Meter) -> OperationStream {
    let mut stream = OperationStream {
        events: [0; 64],
        len: 0,
    };
    for event in state.events[..state.len].iter().flatten() {
        if event.kind == AuthorityWorkV1::Operation && event.amount != 0 {
            assert!(
                stream.len < stream.events.len(),
                "fixed operation stream capacity"
            );
            stream.events[stream.len] = event.amount;
            stream.len += 1;
        }
    }
    stream
}
fn dispatches(state: &Meter) -> usize {
    state.events[..state.len]
        .iter()
        .flatten()
        .filter(|e| e.kind == AuthorityWorkV1::Operation && e.amount == 193 && e.accepted)
        .count()
}
fn assert_limit(error: Error, resource: &'static str, limit: usize) {
    assert_eq!(
        error,
        Error::Observed(I2paErrorV1::ResourceLimitExceeded { resource, limit })
    );
}
fn assert_evidence(error: Error, owner: DefId, node: MonoCatId) {
    assert_eq!(
        error,
        Error::Observed(I2paErrorV1::SourceRelationship(
            candidate::C12ErrorV1::StaticEvidenceSurvived { owner, node },
        ))
    );
}

enum Shape {
    Leaf,
    Repeated,
    Split,
}
struct Fixture {
    module: MonoCatModule,
    mode: PrivateI2paSourceModeV1,
    root: MonoCatId,
    target: MonoCatId,
    unreachable: Option<MonoCatId>,
}
fn fixture(owners: usize, shape: Shape, unreachable: bool) -> Fixture {
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let left = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
    let (root, target) = match shape {
        Shape::Leaf => (left, left),
        Shape::Repeated => {
            let root = module.graph.add_node(
                MonoCatNode::CatFanout { left, right: left },
                SourceAnchor::Unknown,
            );
            (root, left)
        }
        Shape::Split => {
            let right = module
                .graph
                .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown);
            let root = module.graph.add_node(
                MonoCatNode::CatFanout { left, right },
                SourceAnchor::Unknown,
            );
            (root, right)
        }
    };
    let unreachable = unreachable.then(|| {
        module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Unknown)
    });
    for owner in 0..owners {
        module.definitions.push(MonoCatDefinition {
            name: format!("evid_owner_{owner}"),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Unknown,
        });
    }
    let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: scalar,
        codomain: scalar,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    for owner in module.definitions.keys() {
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(scalar);
    }
    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(n, owner)| (owner, n as u32 + 1))
            .collect(),
    );
    // V4 runs only on the Evidence-free positive. The malformed controls below
    // keep this topology as explicitly stale extent-only predecessor input.
    module.callable_topology = Some(cm::build_topology_for_test(&module).unwrap());
    Fixture {
        module,
        mode,
        root,
        target,
        unreachable,
    }
}
fn acquired(f: &Fixture, expected: [usize; 6], run: impl FnOnce(&Acquired<'_>, Bounds)) {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let disabled = AuthorityObservationV1::disabled();
    // Each call acquires a fresh producer AND independent reverse B12 census.
    // Nothing from a positive Acquired is copied into the negative one.
    let input = dimensions::acquire(
        &f.module,
        None,
        &f.mode,
        &disabled,
        ALLOWANCE,
        &hmeta_profile,
    )
    .unwrap();
    input.check_extents(&disabled, 0).unwrap();
    assert!(std::ptr::eq(input.module, &f.module));
    let b12 = input.b12.as_ref().unwrap();
    assert_eq!(b12.scalars.source_operands(), expected);
    assert_eq!(b12.retained.total, 0);
    assert!(b12.retained.ord.iter().all(|x| *x == 0));
    assert!(b12.retained.trav.iter().all(|x| *x == 0));
    let bounds = Bounds::query(&input, &disabled).unwrap();
    assert_eq!(bounds.scalars, expected);
    assert_eq!((bounds.local, bounds.uses, bounds.traversal), (0, 0, 0));
    run(&input, bounds);
}
fn positive(f: &Fixture, expected: [usize; 6], per_owner: u64) {
    acquired(f, expected, |input, bounds| {
        for reverse in [false, true] {
            let parts = scan(
                input,
                reverse,
                bounds,
                1,
                &AuthorityObservationV1::disabled(),
                ALLOWANCE,
                0,
            )
            .unwrap();
            assert!(
                parts
                    .definitions
                    .iter()
                    .all(|row| row.structural_occurrences == per_owner)
            );
            assert!(
                parts.constructions.is_empty() && parts.direct.is_empty() && parts.uses.is_empty()
            );
        }
    });
}
fn corrupt(f: &mut Fixture, node: MonoCatId) {
    // The EvidenceId/operation are raw payload bytes, not a valid source entry.
    f.module.graph.nodes[node] = MonoCatNode::CatEvidenceOperation {
        evidence: EvidenceId::new(0),
        operation: 7,
    };
}
fn refused_leaf_event(trace: Trace, popped: bool, checked: bool) {
    assert_eq!((trace.len, trace.exits, trace.parts), (1, 1, 0));
    let event = trace.events[0].unwrap();
    assert_eq!(event.frontier, usize::from(!popped));
    assert_eq!(event.scalars, [usize::from(popped), 0, 0, 0, 0, 0]);
    assert_eq!(
        (event.popped, event.read, event.checked, event.protected),
        (popped, checked, checked, false)
    );
    assert_eq!(
        (
            event.stamp,
            event.ordinal,
            event.site,
            event.current_helper,
            event.row
        ),
        (
            Some(usize::MAX),
            Some(0),
            Some(usize::MAX),
            Some(usize::MAX),
            Some(0)
        )
    );
    assert_eq!((event.constructions, event.uses), (0, 0));
}

#[test]
fn s4_evid_n15_zero_use_fresh_acquisition_both_orders() {
    let mut f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    let node = f.target;
    corrupt(&mut f, node);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            let (observer, spend) = meter(usize::MAX, usize::MAX);
            start_trace();
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("N15 published Parts")
            };
            assert_evidence(error, DefId::new(0), node);
            assert_eq!(observer.failure(), None);
            assert_eq!((spend.borrow().operations, spend.borrow().visits), (345, 1));
            assert_eq!(
                nonzero_operations(&spend.borrow()).as_slice(),
                &[64, 56, 3, 12, 16, 1, 193]
            );
            refused_leaf_event(take_trace(), true, true);
        }
    });
}

#[test]
fn s4_evid_root_nested_shared_and_prior_effect_prefix() {
    for root_corruption in [true, false] {
        let mut f = fixture(2, Shape::Repeated, false);
        positive(&f, [6, 4, 1, 0, 0, 0], 3);
        let node = if root_corruption { f.root } else { f.target };
        corrupt(&mut f, node);
        // Replacing the root removes both child paths. This must be a fresh
        // census of [2,0,0,...], never the positive [6,4,1,...].
        let expected = if root_corruption {
            [2, 0, 0, 0, 0, 0]
        } else {
            [6, 4, 1, 0, 0, 0]
        };
        acquired(&f, expected, |input, bounds| {
            for reverse in [false, true] {
                let (observer, state) = meter(usize::MAX, usize::MAX);
                start_trace();
                let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                    panic!("reachable Evidence published Parts")
                };
                let owner = DefId::new(usize::from(reverse));
                assert_evidence(error, owner, node);
                // Independent literal prefix: headers64 + arrays112 + offsets/arms5
                // + owner12 + Pending16+1 = 210. Root193; if nested, root
                // construction40 + child Pending16+1 + enumeration8+9 + leaf193.
                assert_eq!(
                    (state.borrow().operations, state.borrow().visits),
                    if root_corruption { (403, 1) } else { (670, 6) },
                );
                assert_eq!(observer.failure(), None);
                let trace = take_trace();
                assert_eq!(
                    (trace.len, trace.exits, trace.parts),
                    (if root_corruption { 1 } else { 2 }, 1, 0)
                );
                let target = trace.events[trace.len - 1].unwrap();
                assert_eq!(
                    (
                        target.owner,
                        target.node,
                        target.read,
                        target.checked,
                        target.protected
                    ),
                    (owner, node, true, true, false)
                );
                assert_eq!(target.row, Some(if root_corruption { 0 } else { 1 }));
                assert_eq!(
                    (target.stamp, target.ordinal, target.site),
                    (Some(usize::MAX), Some(0), Some(usize::MAX))
                );
                if !root_corruption {
                    assert!(trace.events[0].unwrap().protected);
                }
            }
        });
    }
    let mut f = fixture(1, Shape::Split, false);
    positive(&f, [3, 2, 1, 0, 0, 0], 3);
    let node = f.target;
    corrupt(&mut f, node);
    acquired(&f, [3, 2, 1, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            let (observer, state) = meter(usize::MAX, usize::MAX);
            start_trace();
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("later Evidence published Parts")
            };
            assert_evidence(error, DefId::new(0), node);
            // Independent split prefix: 64+88+3+12+16+1 + root193+40
            // + child Pending16+1+8+9 + left193+40 + right193 = 877.
            assert_eq!((state.borrow().operations, state.borrow().visits), (877, 7));
            assert_eq!(observer.failure(), None);
            let trace = take_trace();
            assert_eq!((trace.len, trace.exits, trace.parts), (3, 1, 0));
            assert!(trace.events[0].unwrap().protected && trace.events[1].unwrap().protected);
            let target = trace.events[2].unwrap();
            assert_eq!(
                (target.frontier, target.scalars, target.row),
                (0, [3, 2, 1, 0, 0, 0], Some(2))
            );
            assert!(target.popped && target.read && target.checked && !target.protected);
            assert_eq!(
                (
                    target.stamp,
                    target.ordinal,
                    target.site,
                    target.current_helper
                ),
                (
                    Some(usize::MAX),
                    Some(0),
                    Some(usize::MAX),
                    Some(usize::MAX)
                )
            );
            assert_eq!((target.constructions, target.uses), (0, 0));
        }
    });
}

#[test]
fn s4_evid_unreachable_allocated_evidence_keeps_normal_catalogue() {
    let mut f = fixture(1, Shape::Leaf, true);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    let node = f.unreachable.unwrap();
    corrupt(&mut f, node);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        assert_eq!(bounds.nodes, 2); // storage counts allocated, guard counts rooted
        start_trace();
        let catalogue =
            catalogue::read_checked(input, &AuthorityObservationV1::disabled(), ALLOWANCE).unwrap();
        let trace = take_trace();
        assert_eq!((trace.len, trace.exits, trace.parts), (2, 2, 2));
        assert!(
            trace.events[..trace.len]
                .iter()
                .flatten()
                .all(|event| event.node == f.root && event.protected)
        );
        assert_eq!(catalogue.definitions[0].structural_occurrences, 1);
    });
}

#[test]
fn s4_evid_operation193_and_recordvisit_exact_one_short() {
    assert_eq!(PREFIX, 152);
    assert_eq!(PREFIX + 193, 345);
    let mut f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    // Exact dispatch on Identity reaches the later 40 request, not whole success.
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            let (observer, state) = meter(345, usize::MAX);
            start_trace();
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("dispatch cap is not whole scan cap")
            };
            assert_limit(error, "S4-EVID Operation", 345);
            assert_eq!((state.borrow().operations, state.borrow().visits), (345, 1));
            assert_eq!(
                state.borrow().events[state.borrow().len - 1],
                Some(Charge {
                    kind: AuthorityWorkV1::Operation,
                    amount: 40,
                    accepted: false
                })
            );
            let trace = take_trace();
            assert!(trace.events[0].unwrap().protected);
            assert_eq!((trace.exits, trace.parts), (1, 0));
        }
    });
    let node = f.target;
    corrupt(&mut f, node);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            for (op_cap, visit_cap, operations, visits, denied) in [
                (344, usize::MAX, 152, 1, (AuthorityWorkV1::Operation, 193)),
                (usize::MAX, 0, 152, 0, (AuthorityWorkV1::RecordVisit, 1)),
            ] {
                let (observer, state) = meter(op_cap, visit_cap);
                start_trace();
                let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                    panic!("short cap published Parts")
                };
                let (resource, limit) = if visit_cap == 0 {
                    ("S4-EVID RecordVisit", visit_cap)
                } else {
                    ("S4-EVID Operation", op_cap)
                };
                assert_limit(error, resource, limit);
                assert_eq!(
                    (state.borrow().operations, state.borrow().visits),
                    (operations, visits)
                );
                assert_eq!(dispatches(&state.borrow()), 0);
                assert_eq!(
                    state.borrow().events[state.borrow().len - 1],
                    Some(Charge {
                        kind: denied.0,
                        amount: denied.1,
                        accepted: false
                    })
                );
                refused_leaf_event(take_trace(), false, false);
            }
            let (observer, state) = meter(345, 1);
            start_trace();
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("semantic guard published Parts")
            };
            assert_evidence(error, DefId::new(0), node);
            assert_eq!((state.borrow().operations, state.borrow().visits), (345, 1));
            assert_eq!(observer.failure(), None);
            refused_leaf_event(take_trace(), true, true);
        }
    });
}

#[test]
fn s4_evid_literal593_and_repeated_pair_delta() {
    assert_eq!(LEAF_OPERATIONS.iter().sum::<usize>(), 593);
    let f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            let (observer, state) = meter(593, usize::MAX);
            start_trace();
            let parts = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0).unwrap();
            assert_eq!(parts.definitions[0].structural_occurrences, 1);
            assert_eq!(
                nonzero_operations(&state.borrow()).as_slice(),
                LEAF_OPERATIONS.as_slice()
            );
            assert_eq!((state.borrow().operations, state.borrow().visits), (593, 1));
            let trace = take_trace();
            assert_eq!((trace.len, trace.exits, trace.parts), (1, 1, 1));
            let (observer, state) = meter(592, usize::MAX);
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("whole one-short published Parts")
            };
            assert_limit(error, "S4-EVID Operation", 592);
            assert_eq!(state.borrow().operations, 545);
            assert_eq!(
                state.borrow().events[state.borrow().len - 1],
                Some(Charge {
                    kind: AuthorityWorkV1::Operation,
                    amount: 48,
                    accepted: false
                })
            );
        }
    });
    let f = fixture(2, Shape::Repeated, false);
    positive(&f, [6, 4, 1, 0, 0, 0], 3);
    acquired(&f, [6, 4, 1, 0, 0, 0], |input, _| {
        let (observer, state) = meter(usize::MAX, usize::MAX);
        start_trace();
        let catalogue = catalogue::read_checked(input, &observer, ALLOWANCE).unwrap();
        let trace = take_trace();
        assert_eq!((trace.len, trace.exits, trace.parts), (12, 2, 2));
        assert_eq!(dispatches(&state.borrow()), 12); // independently 2 owners * 3 paths * 2 orders
        let expected_owners = [0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0];
        let expected_nodes = [1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0];
        let expected_ordinals = [1, 1, 2, 1, 1, 2, 1, 1, 2, 1, 1, 2];
        for index in 0..12 {
            let event = trace.events[index].unwrap();
            assert_eq!(
                (event.owner.index(), event.node.index(), event.ordinal),
                (
                    expected_owners[index],
                    expected_nodes[index],
                    Some(expected_ordinals[index])
                )
            );
            assert!(event.read && event.checked && event.protected);
        }
        assert!(
            catalogue
                .definitions
                .iter()
                .all(|row| row.structural_occurrences == 3)
        );
        assert!(catalogue.direct.is_empty() && catalogue.uses.is_empty());
        assert_eq!(observer.failure(), None);
    });
}

#[test]
fn s4_evid_actual_carrier_frozen_adapter_and_first_sticky_failure() {
    let mut f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    let node = f.target;
    corrupt(&mut f, node);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        let observer = AuthorityObservationV1::disabled();
        let Err(local) = scan(input, false, bounds, 1, &observer, ALLOWANCE, 0) else {
            panic!("typed guard not reached")
        };
        let carried = super::super::super::error(local, ALLOWANCE.scratch_bytes);
        let (stage, cause) = candidate::frozen_source_failure(observer.failure(), carried);
        assert_eq!(stage, candidate::I2paFailureStageV1::FrozenSourceDerivation);
        assert_eq!(
            cause,
            I2paErrorV1::SourceRelationship(candidate::C12ErrorV1::StaticEvidenceSurvived {
                owner: DefId::new(0),
                node
            })
        );
        assert_eq!(observer.failure(), None);
        assert!(input.module.callable_topology.is_some()); // borrowed source remains owned by f
        assert_eq!(candidate::neutral_meter::outer_error_code(&cause), 34);

        let (observer, state) = meter(0, usize::MAX);
        assert!(observer.charge(AuthorityWorkV1::Operation, 1).is_err());
        let first = observer.failure();
        let error = candidate::c4_static_evidence_survived(&observer, DefId::new(0), node);
        assert_eq!(
            error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "S4-EVID Operation",
                limit: 0
            }
        );
        let (stage, selected) = candidate::frozen_source_failure(
            first,
            I2paErrorV1::SourceRelationship(candidate::C12ErrorV1::StaticEvidenceSurvived {
                owner: DefId::new(0),
                node,
            }),
        );
        assert_eq!(
            (stage, selected),
            (candidate::I2paFailureStageV1::FrozenSourceDerivation, error)
        );
        assert_eq!(observer.failure(), first);
        assert_eq!((state.borrow().len, state.borrow().operations), (1, 0));
    });
}

#[test]
fn s4_evid_earlier_extent_storage_resource_and_missing_node() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let mut f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    let node = f.target;
    corrupt(&mut f, node);
    acquired(&f, [1, 0, 0, 0, 0, 0], |input, bounds| {
        for reverse in [false, true] {
            let mut inconsistent = bounds;
            inconsistent.scalars[0] = 0; // bounded operand fault; Acquired untouched
            start_trace();
            assert!(matches!(
                scan(
                    input,
                    reverse,
                    inconsistent,
                    1,
                    &AuthorityObservationV1::disabled(),
                    ALLOWANCE,
                    0
                ),
                Err(Error::ExtentMismatch)
            ));
            let trace = take_trace();
            assert_eq!((trace.len, trace.exits, trace.parts), (1, 1, 0));
            assert!(trace.events[0].unwrap().popped && !trace.events[0].unwrap().read);
            start_trace();
            assert!(matches!(
                scan(
                    input,
                    reverse,
                    bounds,
                    1,
                    &AuthorityObservationV1::disabled(),
                    Allowance { scratch_bytes: 0 },
                    0
                ),
                Err(Error::ScratchAllowance)
            ));
            let trace = take_trace();
            assert_eq!((trace.len, trace.exits, trace.parts), (0, 1, 0));
            let (observer, state) = meter(0, usize::MAX);
            start_trace();
            let Err(error) = scan(input, reverse, bounds, 1, &observer, ALLOWANCE, 0) else {
                panic!("early resource denial published Parts")
            };
            assert_limit(error, "S4-EVID Operation", 0);
            let trace = take_trace();
            assert_eq!((trace.len, trace.exits, trace.parts), (0, 1, 0));
            assert_eq!(state.borrow().operations, 0);
        }
    });
    // Missing root refuses during actual acquisition, before SC is called.
    f.module.definitions[DefId::new(0)].root = MonoCatId::new(999);
    assert!(matches!(
        dimensions::acquire(
            &f.module,
            None,
            &f.mode,
            &AuthorityObservationV1::disabled(),
            ALLOWANCE,
            &hmeta_profile
        ),
        Err(Error::MissingObject)
    ));
    // Actual fallible allocator capacity rejection, without asking for memory.
    // Component control only: no claim that this ran inside a full SC scan.
    assert!(matches!(
        dimensions::reserve::<u64>(usize::MAX),
        Err(Error::AllocationInterrupted)
    ));
}

#[test]
fn s4_evid_v4_preemption_not_reached_and_owning_none_custody() {
    let mut f = fixture(1, Shape::Leaf, false);
    positive(&f, [1, 0, 0, 0, 0, 0], 1);
    // The existing helper validates real erasure and clears topology. Use it
    // only on this valid positive, never on the malformed Evidence input.
    let source = candidate::semantically_typed_fixture(f.module.clone());
    let original = source.clone();
    assert!(original.module().callable_topology.is_none());
    let result = candidate::PrivateI2paConstructionSessionV1::fixture(
        source,
        [(DefId::new(0), 1)].into_iter().collect(),
        candidate::I2paLimitsV1::default(),
        Some(candidate::I2paFailureStageV1::FrozenSourceDerivation),
    )
    .prepare();
    let candidate::PrivateI2paPrepareResultV1::Rejected(failure) = result else {
        panic!("injected valid-source stage")
    };
    assert_eq!(
        failure.stage,
        candidate::I2paFailureStageV1::FrozenSourceDerivation
    );
    assert_eq!(
        failure.error,
        I2paErrorV1::InjectedFailure(candidate::I2paFailureStageV1::FrozenSourceDerivation)
    );
    assert!(failure.blocked.is_none());
    assert!(candidate::semantic_authority_preserved_for_test(
        &original,
        &failure.source
    ));
    assert!(failure.source.module().callable_topology.is_none());
    let node = f.target;
    corrupt(&mut f, node);
    start_trace();
    assert!(matches!(cm::build_topology_for_test(&f.module),
        Err(cm::CallableMaterializationError::StaticEvidenceSurvived(id)) if id == node));
    let trace = take_trace();
    assert_eq!((trace.len, trace.exits, trace.parts), (0, 0, 0));
    // V4 component preemption is observed here. Full prepare on malformed raw
    // source is not reachable through the real erasure-validating wrapper;
    // E-EVID owning-stage execution remains NOT REACHED, not an invented owner.
}

#[test]
fn s4_evid_actual_error_layouts_and_equality_compile() {
    fn actual<T: std::fmt::Debug + Eq>(label: &str) {
        println!(
            "S4_EVID_LAYOUT {label} {} {} {}",
            std::any::type_name::<T>(),
            std::mem::size_of::<T>(),
            std::mem::align_of::<T>()
        );
    }
    actual::<candidate::C12ErrorV1>("C12ErrorV1");
    actual::<I2paErrorV1>("I2paErrorV1");
    actual::<dimensions::Error>("DA::Error");
    actual::<candidate::I2paFailureStageV1>("I2paFailureStageV1");
    actual::<dimensions::complete::MetaErrorV1>("MetaErrorV1");
    actual::<candidate::i3a_private_adapter::I3aResourceErrorV1>("I3aResourceErrorV1");
}
