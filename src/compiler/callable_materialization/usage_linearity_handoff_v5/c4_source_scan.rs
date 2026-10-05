//! C4 Slice 3: the V5-owned source scanner and construction-site rule.
//!
//! The scanner is a depth-indexed preorder walk of one owner's tree unfolding
//! with one path buffer. It keeps no occurrence list, path map or visited set
//! and reads no V4 product. With checked `ScanTotals` it reserves its stack and
//! path capacity once per run, guards every visit and push against the checked
//! operands before the effect, and reconciles at the end: six walk scalars
//! after a full scan, or W_cc after a helper scan. Without totals (tests and the
//! native prospective entrances) it keeps the census thresholds as its inner
//! guards and reconciles nothing; such runs are never the source-association
//! precondition, which acquisition's catalogue owns.

use super::*;
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::callable_topology::{CaptureModeRequirement, CaptureSource, LogicalCapturePath};

#[cfg(test)]
#[path = "c4_source_scan_tests.rs"]
mod tests;

/// The six checked L2 walk scalars and the masked CurrentClosure work W_cc.
/// `Census::finish` moves them out of the census at L4, before the current
/// counts are masked; reverse F authentication drops them. They never enter
/// the Retained census consumed at the A/B boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScanTotals {
    pub(super) occurrences: usize,
    pub(super) path_elements: usize,
    pub(super) maximum_depth: usize,
    pub(super) direct_calls: usize,
    pub(super) iterations: usize,
    pub(super) current_closures: usize,
    pub(super) current_closure_work: usize,
}

/// Bounded diagnostic selectors; they never enter identity bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScanField {
    Occurrences,
    PathElements,
    MaximumDepth,
    DirectCalls,
    Iterations,
    CurrentClosures,
    CurrentClosureWork,
    /// A node, definition or child edge the walk must read is absent.
    Structure,
}

/// `Guard` refuses before an effect; `Reconcile` refuses at the end of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScanCheck {
    Guard,
    Reconcile,
    Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ScanFailure {
    /// The observer refused a debit; its sticky failure is the reported cause.
    Observed(I1Error),
    /// An inner census threshold on an entrance without checked totals.
    Limit {
        resource: &'static str,
        limit: usize,
    },
    Mismatch {
        check: ScanCheck,
        field: ScanField,
    },
}

impl From<I1Error> for ScanFailure {
    fn from(error: I1Error) -> Self {
        Self::Observed(error)
    }
}

impl From<ScanFailure> for I1Error {
    fn from(failure: ScanFailure) -> Self {
        match failure {
            ScanFailure::Observed(error) => error,
            ScanFailure::Limit { resource, limit } => {
                I1Error::ResourceLimitExceeded { resource, limit }
            }
            ScanFailure::Mismatch { check, field } => I1Error::SourceScanMismatch { check, field },
        }
    }
}

fn structure() -> ScanFailure {
    ScanFailure::Mismatch {
        check: ScanCheck::Source,
        field: ScanField::Structure,
    }
}

/// One path occurrence handed to a consumer, borrowed from the scanner.
pub(super) struct ScanVisit<'a> {
    pub(super) owner: DefId,
    pub(super) node: MonoCatId,
    pub(super) value: &'a MonoCatNode,
    pub(super) path: &'a [u16],
}

#[derive(Clone, Copy)]
struct Frame {
    node: MonoCatId,
    children: usize,
    next: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tally {
    occurrences: usize,
    path_elements: usize,
    maximum_depth: usize,
    direct_calls: usize,
    iterations: usize,
    current_closures: usize,
}

/// Same edges and order as `MonoCatNode::visit_children`.
pub(super) fn child_count(value: &MonoCatNode) -> Result<usize, ScanFailure> {
    use MonoCatNode::*;
    Ok(match value {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatSelect { .. } | CatIf { .. } => 3,
        CatEval { arguments, .. } => arguments.len().checked_add(1).ok_or_else(structure)?,
        CatApplyStatic { .. } | CatIterate { .. } | CatCaptureAccess { .. } | Metadata { .. } => 1,
        Drop { cascade, .. } | RcInc { cascade, .. } => 1 + usize::from(cascade.is_some()),
        CatIdentity
        | CatFst
        | CatSnd
        | CatUnit
        | CatInl
        | CatInr
        | CatPrimitive { .. }
        | CatEvidenceOperation { .. }
        | CatConstant(_)
        | CatCurry { .. }
        | CatUncurry { .. }
        | CatFix { .. }
        | CatCurrentClosure
        | CatTailRec { .. } => 0,
    })
}

/// One separately priced request. Test builds mark it with a named operation
/// boundary on each side, so a control can bound exactly this request with a
/// real resource window; the debit itself is unchanged.
#[cfg_attr(test, track_caller)]
pub(super) fn named_charge(
    observer: &AuthorityObservationV1,
    name: &'static str,
    work: AuthorityWorkV1,
    amount: usize,
) -> Result<(), I1Error> {
    #[cfg(test)]
    observer.operation_boundary(name, false);
    #[cfg(not(test))]
    let _ = name;
    observer.charge(work, amount)?;
    #[cfg(test)]
    observer.operation_boundary(name, true);
    Ok(())
}

/// The `ordinal`-th child through `visit_children` with a position counter.
fn nth_child(value: &MonoCatNode, ordinal: usize) -> Option<MonoCatId> {
    let mut position = 0usize;
    let mut selected = None;
    value.visit_children(|child| {
        if position == ordinal {
            selected = Some(child);
        }
        position += 1;
    });
    selected
}

/// One scanner run: a full scan over every owner, or a helper scan over the
/// recursive-authority helpers. Capacity is reserved once and reused by owners.
pub(super) struct SourceScan<'a> {
    module: &'a MonoCatModule,
    observer: &'a AuthorityObservationV1,
    totals: Option<ScanTotals>,
    decreasing: bool,
    stack: Vec<Frame>,
    path: Vec<u16>,
    tally: Tally,
    #[cfg(test)]
    run: Option<usize>,
}

impl<'a> SourceScan<'a> {
    /// Run capacity, when checked totals are supplied: Operation 2 before the
    /// stack (max_depth + 1 frames) and the path buffer (max_depth ordinals)
    /// are allocated. Their disposal is prepaid here.
    pub(super) fn new(
        module: &'a MonoCatModule,
        observer: &'a AuthorityObservationV1,
        totals: Option<&ScanTotals>,
        order: TraversalOrder,
    ) -> Result<Self, ScanFailure> {
        #[cfg(test)]
        let (run, totals) = hooks::begin_run(totals.copied());
        #[cfg(not(test))]
        let totals = totals.copied();
        let (stack, path) = match &totals {
            Some(checked) => {
                observer.charge(AuthorityWorkV1::Operation, 2)?;
                let frames = observer.add(checked.maximum_depth, 1)?;
                (
                    Vec::with_capacity(frames),
                    Vec::with_capacity(checked.maximum_depth),
                )
            }
            None => (Vec::new(), Vec::new()),
        };
        Ok(Self {
            module,
            observer,
            totals,
            decreasing: order == TraversalOrder::Reverse,
            stack,
            path,
            tally: Tally::default(),
            #[cfg(test)]
            run,
        })
    }

    /// Scans one owner's tree, handing every path occurrence to `visit` in
    /// preorder: increasing child ordinals forward, decreasing in reverse.
    pub(super) fn owner<E, F>(&mut self, owner: DefId, mut visit: F) -> Result<(), E>
    where
        E: From<ScanFailure>,
        F: FnMut(ScanVisit<'_>) -> Result<(), E>,
    {
        let module = self.module;
        // Owner entry: owner and root read, root frame, header reset.
        self.observer
            .charge(AuthorityWorkV1::Operation, 16)
            .map_err(ScanFailure::from)?;
        let root = module.definitions.get(owner).ok_or_else(structure)?.root;
        self.stack.clear();
        self.path.clear();
        self.stack.push(Frame {
            node: root,
            children: 0,
            next: 0,
        });
        self.visit_top(owner, &mut visit)?;
        loop {
            #[cfg(test)]
            if let Some(frame) = self.stack.last_mut() {
                *frame = hooks::child_step(self.run, owner, *frame);
            }
            if self.stack.is_empty() {
                break;
            }
            // The frame read and the next-child/exhausted comparison, admitted
            // before the predicate runs (R1, C-S3-1). Each branch then pays
            // its own remainder before its effect.
            named_charge(
                self.observer,
                "c4 scan predicate",
                AuthorityWorkV1::Operation,
                1,
            )
            .map_err(ScanFailure::from)?;
            let top = *self.stack.last().ok_or_else(structure)?;
            #[cfg(test)]
            hooks::tap(hooks::Event::Predicate { run: self.run });
            if top.next < top.children {
                // Child lookup: the k-th child through visit_children.
                self.observer
                    .charge(AuthorityWorkV1::Operation, top.children)
                    .map_err(ScanFailure::from)?;
                let ordinal = if self.decreasing {
                    top.children - 1 - top.next
                } else {
                    top.next
                };
                #[cfg(test)]
                let ordinal = hooks::child_ordinal(self.run, owner, top.node, ordinal);
                let parent = module.graph.nodes.get(top.node).ok_or_else(structure)?;
                let child = nth_child(parent, ordinal).ok_or_else(structure)?;
                let label = u16::try_from(ordinal).map_err(|_| structure())?;
                if let Some(frame) = self.stack.last_mut() {
                    frame.next += 1;
                }
                // Push: depth guard, path push, frame push.
                self.observer
                    .charge(AuthorityWorkV1::Operation, 4)
                    .map_err(ScanFailure::from)?;
                if let Some(checked) = &self.totals
                    && self.path.len() >= checked.maximum_depth
                {
                    return Err(ScanFailure::Mismatch {
                        check: ScanCheck::Guard,
                        field: ScanField::MaximumDepth,
                    }
                    .into());
                }
                self.path.push(label);
                self.stack.push(Frame {
                    node: child,
                    children: 0,
                    next: 0,
                });
                self.visit_top(owner, &mut visit)?;
            } else {
                // Frame pop and path pop.
                self.observer
                    .charge(AuthorityWorkV1::Operation, 2)
                    .map_err(ScanFailure::from)?;
                self.stack.pop();
                if !self.stack.is_empty() {
                    self.path.pop();
                }
                #[cfg(test)]
                hooks::tap(hooks::Event::Pop { run: self.run });
            }
        }
        Ok(())
    }

    /// Visit: RecordVisit 1, then Operation 32 for the guard, node read,
    /// tallies and dispatch. The guard precedes every effect of the visit.
    fn visit_top<E, F>(&mut self, owner: DefId, visit: &mut F) -> Result<(), E>
    where
        E: From<ScanFailure>,
        F: FnMut(ScanVisit<'_>) -> Result<(), E>,
    {
        self.observer
            .charge(AuthorityWorkV1::RecordVisit, 1)
            .map_err(ScanFailure::from)?;
        self.observer
            .charge(AuthorityWorkV1::Operation, 32)
            .map_err(ScanFailure::from)?;
        let depth = self.path.len();
        let occurrences = self
            .tally
            .occurrences
            .checked_add(1)
            .ok_or_else(structure)?;
        let path_elements = self
            .tally
            .path_elements
            .checked_add(depth)
            .ok_or_else(structure)?;
        match &self.totals {
            Some(checked) => {
                if occurrences > checked.occurrences {
                    return Err(ScanFailure::Mismatch {
                        check: ScanCheck::Guard,
                        field: ScanField::Occurrences,
                    }
                    .into());
                }
            }
            None => {
                // The census thresholds, as the L2 walk applies them.
                let limits = crate::compiler::callable_materialization::TopologyLimits::default();
                if occurrences > limits.structural_occurrences {
                    return Err(ScanFailure::Limit {
                        resource: "C4-S3 source scan occurrences",
                        limit: limits.structural_occurrences,
                    }
                    .into());
                }
                if path_elements
                    .checked_mul(2)
                    .is_none_or(|doubled| doubled > limits.structural_path_ordinals)
                {
                    return Err(ScanFailure::Limit {
                        resource: "C4-S3 source scan path elements",
                        limit: limits.structural_path_ordinals,
                    }
                    .into());
                }
            }
        }
        let module = self.module;
        let node = self.stack.last().ok_or_else(structure)?.node;
        let value = module.graph.nodes.get(node).ok_or_else(structure)?;
        let children = child_count(value)?;
        if children > usize::from(u16::MAX) + 1 {
            return Err(structure().into());
        }
        // K3: the live logical window, frames and path ordinals, at this visit.
        #[cfg(test)]
        hooks::window(self.run, self.stack.len(), self.path.len());
        // The census predicates (direct calls, iterations, raw CurrentClosure).
        let tally = &mut self.tally;
        tally.occurrences = occurrences;
        tally.path_elements = path_elements;
        tally.maximum_depth = tally.maximum_depth.max(depth);
        match value {
            MonoCatNode::CatEval { closure, .. } => {
                if matches!(
                    module.graph.nodes.get(*closure),
                    Some(MonoCatNode::CatCurrentClosure)
                ) {
                    tally.direct_calls = tally.direct_calls.checked_add(1).ok_or_else(structure)?;
                }
            }
            MonoCatNode::CatApplyStatic { .. } | MonoCatNode::CatTailRec { .. } => {
                tally.direct_calls = tally.direct_calls.checked_add(1).ok_or_else(structure)?;
            }
            MonoCatNode::CatIterate { .. } => {
                tally.iterations = tally.iterations.checked_add(1).ok_or_else(structure)?;
            }
            MonoCatNode::CatCurrentClosure => {
                tally.current_closures = tally
                    .current_closures
                    .checked_add(1)
                    .ok_or_else(structure)?;
            }
            _ => {}
        }
        if let Some(frame) = self.stack.last_mut() {
            frame.children = children;
        }
        visit(ScanVisit {
            owner,
            node,
            value,
            path: &self.path,
        })
    }

    /// Full-scan reconciliation, Operation 6: one comparison per checked
    /// scalar. Entrances without totals reconcile nothing and pay nothing.
    pub(super) fn reconcile_full(&self) -> Result<(), ScanFailure> {
        let Some(checked) = &self.totals else {
            return Ok(());
        };
        self.observer.charge(AuthorityWorkV1::Operation, 6)?;
        for (field, actual, expected) in [
            (
                ScanField::Occurrences,
                self.tally.occurrences,
                checked.occurrences,
            ),
            (
                ScanField::PathElements,
                self.tally.path_elements,
                checked.path_elements,
            ),
            (
                ScanField::MaximumDepth,
                self.tally.maximum_depth,
                checked.maximum_depth,
            ),
            (
                ScanField::DirectCalls,
                self.tally.direct_calls,
                checked.direct_calls,
            ),
            (
                ScanField::Iterations,
                self.tally.iterations,
                checked.iterations,
            ),
            (
                ScanField::CurrentClosures,
                self.tally.current_closures,
                checked.current_closures,
            ),
        ] {
            if actual != expected {
                return Err(ScanFailure::Mismatch {
                    check: ScanCheck::Reconcile,
                    field,
                });
            }
        }
        self.mark_release();
        Ok(())
    }

    /// K2: a checked run ends at its reconciliation. The scanner's stack and
    /// path buffers are then released with the scanner, unpaid and unrefunded
    /// (their disposal was prepaid with the capacity debit).
    fn mark_release(&self) {
        #[cfg(test)]
        {
            self.observer
                .operation_boundary("c4 source scan release", false);
            self.observer
                .operation_boundary("c4 source scan release", true);
        }
    }

    /// Helper-scan reconciliation, Operation 1: the CurrentClosure occurrences
    /// emitted from the recursive-authority helpers against W_cc.
    pub(super) fn reconcile_helpers(&self) -> Result<(), ScanFailure> {
        let Some(checked) = &self.totals else {
            return Ok(());
        };
        self.observer.charge(AuthorityWorkV1::Operation, 1)?;
        if self.tally.current_closures != checked.current_closure_work {
            return Err(ScanFailure::Mismatch {
                check: ScanCheck::Reconcile,
                field: ScanField::CurrentClosureWork,
            });
        }
        self.mark_release();
        Ok(())
    }
}

/// The V5 site rule's core for a noncurrent construction occurrence: helper,
/// kind and protocol, Operation 40 before the effect (acquisition's rate for
/// the same branch). Classification by node kind, including the static-target
/// presence read, is part of the visit's dispatch. CurrentClosure and
/// non-construction nodes are not noncurrent sites. Captures are produced once
/// per relation by `source_captures`, never here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SourceSite {
    pub(super) helper: DefId,
    pub(super) kind: CallableConstructionKind,
    pub(super) protocol: CallableEntrySignatureId,
}

pub(super) fn noncurrent_site(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
    value: &MonoCatNode,
    observer: &AuthorityObservationV1,
) -> Result<Option<SourceSite>, I1Error> {
    let (declared, kind) = match value {
        MonoCatNode::CatCurry { func, .. } => (*func, CallableConstructionKind::Curry),
        MonoCatNode::CatFix { func } => (*func, CallableConstructionKind::Fix),
        MonoCatNode::CatUncurry { func } => (*func, CallableConstructionKind::Uncurry),
        MonoCatNode::CatConstant(_) => {
            let Some(declaration) = module
                .static_definition_targets
                .get(node)
                .and_then(|target| *target)
            else {
                return Ok(None);
            };
            (
                declaration,
                CallableConstructionKind::StaticDefinitionReference,
            )
        }
        _ => return Ok(None),
    };
    named_charge(observer, "c4 site rule", AuthorityWorkV1::Operation, 40)?;
    let helper = if kind == CallableConstructionKind::StaticDefinitionReference {
        crate::compiler::callable_materialization::static_callable_target(module, declared)
            .map_err(|_| I1Error::InvalidSourceConstructionSite)?
    } else {
        declared
    };
    let protocol = crate::compiler::callable_materialization::definition_protocol(module, helper)
        .map_err(|_| I1Error::MissingDefinitionProtocol(helper))?;
    if crate::compiler::callable_materialization::protocol_for_node(module, owner, node)
        .map_err(|_| I1Error::InvalidSourceConstructionSite)?
        .is_some_and(|actual| actual != protocol)
    {
        return Err(I1Error::InvalidSourceConstructionSite);
    }
    Ok(Some(SourceSite {
        helper,
        kind,
        protocol,
    }))
}

/// The capture list of one Curry relation, built from source once per
/// relation: per binder i, Operation (8 + i + |capture_source_authorities|)
/// before the authority lookup. Binder zero's admitted debit also prices
/// building the list, so a nonempty list is allocated only after it (R1,
/// C-S3-2); an empty Curry allocates nothing. A repeated binder or a missing
/// authority refuses. Projections are empty and the mode is ByValue, the rule
/// V4 also applies, so the contract bytes are unchanged.
pub(super) fn source_captures(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
    observer: &AuthorityObservationV1,
) -> Result<Vec<LogicalCapturePath>, I1Error> {
    let Some(MonoCatNode::CatCurry { captures, .. }) = module.graph.nodes.get(node) else {
        return Err(I1Error::InvalidSourceConstructionSite);
    };
    let mut paths = Vec::new();
    for (ordinal, binder) in captures.iter().enumerate() {
        let amount = observer.add(
            observer.add(8, ordinal)?,
            module.capture_source_authorities.len(),
        )?;
        named_charge(
            observer,
            "c4 capture binder",
            AuthorityWorkV1::Operation,
            amount,
        )?;
        if ordinal == 0 {
            #[cfg(test)]
            hooks::tap(hooks::Event::CaptureList {
                binders: captures.len(),
            });
            paths.reserve_exact(captures.len());
        }
        if captures[..ordinal].contains(binder) {
            return Err(I1Error::InvalidSourceCapture);
        }
        let source = match module
            .capture_source_authorities
            .get(&(node, *binder))
            .copied()
            .ok_or(I1Error::InvalidSourceCapture)?
        {
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal } => {
                CaptureSource::LocalLexicalBinder { lexical_ordinal }
            }
            CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal } => {
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal }
            }
        };
        paths.push(LogicalCapturePath {
            owner_definition: owner,
            source_binder: *binder,
            source,
            projections: Box::new([]),
            mode: CaptureModeRequirement::ByValue,
        });
    }
    Ok(paths)
}

/// Test-only hooks. They give one checked scanner run a tampered view of the
/// checked totals or alter its child selection; they never touch a limit, a
/// debit, the census or the checked operands themselves. Runs with checked
/// totals take consecutive indices; runs without totals are counted but never
/// hooked. R1 adds effect taps and logical-window maxima, recorded only after
/// `record`; they observe and never change behavior.
#[cfg(test)]
pub(super) mod hooks {
    use super::{Frame, ScanField, ScanTotals};
    use crate::pcg::ids::{DefId, MonoCatId};
    use std::cell::RefCell;

    /// An effect that a control checks for, after or instead of its debit.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub(in super::super) enum Event {
        /// The next-child/exhausted predicate ran (after its admission).
        Predicate { run: Option<usize> },
        /// One frame pop.
        Pop { run: Option<usize> },
        /// A nonempty source capture list was allocated.
        CaptureList { binders: usize },
        /// B emitted one CurrentClosure reference of this helper and path.
        Reference { helper: DefId, path: Vec<u16> },
        /// BB built one uniqueness index of this many entries.
        Index { entries: usize },
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(in super::super) enum Hook {
        /// One checked run sees `field` changed by `delta` (where the result
        /// is a valid count; otherwise its view is unchanged).
        Totals {
            run: usize,
            field: ScanField,
            delta: i64,
        },
        /// In one checked run and owner, select child `with` in place of
        /// child `instead` under every occurrence of the `parent` node.
        Alias {
            run: usize,
            owner: DefId,
            parent: MonoCatId,
            instead: usize,
            with: usize,
        },
        /// In one checked run and owner, skip the subtree reached at child
        /// step `step` (0-based, in visit order) of the first occurrence of
        /// the `parent` node, once.
        Skip {
            run: usize,
            owner: DefId,
            parent: MonoCatId,
            step: usize,
        },
    }

    #[derive(Default)]
    struct State {
        runs: usize,
        checked: usize,
        hook: Option<Hook>,
        skipped: bool,
        /// Effect taps, kept only after `record`.
        events: Option<Vec<Event>>,
        /// Per checked run: the most frames and path ordinals live at a visit.
        windows: Vec<(usize, usize)>,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    /// Resets the run counters, the taps and the windows, and installs at most
    /// one hook for this thread.
    pub(in super::super) fn install(hook: Option<Hook>) {
        STATE.with(|state| {
            *state.borrow_mut() = State {
                hook,
                ..State::default()
            }
        });
    }

    /// Starts keeping effect taps on this thread, until the next `install`.
    pub(in super::super) fn record() {
        STATE.with(|state| state.borrow_mut().events = Some(Vec::new()));
    }

    /// The effect taps kept since `record`, in order.
    pub(in super::super) fn events() -> Vec<Event> {
        STATE.with(|state| state.borrow().events.clone().unwrap_or_default())
    }

    /// Per checked run, the most (frames, path ordinals) live at any visit.
    pub(in super::super) fn windows() -> Vec<(usize, usize)> {
        STATE.with(|state| state.borrow().windows.clone())
    }

    pub(in super::super) fn tap(event: Event) {
        STATE.with(|state| {
            if let Some(events) = state.borrow_mut().events.as_mut() {
                events.push(event);
            }
        });
    }

    pub(super) fn window(run: Option<usize>, frames: usize, path: usize) {
        let Some(run) = run else {
            return;
        };
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            if state.windows.len() <= run {
                state.windows.resize(run + 1, (0, 0));
            }
            let slot = &mut state.windows[run];
            *slot = (slot.0.max(frames), slot.1.max(path));
        });
    }

    /// All scanner runs started on this thread since the last `install`.
    pub(in super::super) fn runs() -> usize {
        STATE.with(|state| state.borrow().runs)
    }

    /// The runs among them that carried checked totals.
    pub(in super::super) fn checked_runs() -> usize {
        STATE.with(|state| state.borrow().checked)
    }

    pub(super) fn begin_run(totals: Option<ScanTotals>) -> (Option<usize>, Option<ScanTotals>) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.runs += 1;
            let run = totals.map(|_| state.checked);
            if run.is_some() {
                state.checked += 1;
            }
            let mut view = totals;
            if let Some(Hook::Totals {
                run: target,
                field,
                delta,
            }) = state.hook
                && run == Some(target)
                && let Some(checked) = view.as_mut()
            {
                let slot = match field {
                    ScanField::Occurrences => Some(&mut checked.occurrences),
                    ScanField::PathElements => Some(&mut checked.path_elements),
                    ScanField::MaximumDepth => Some(&mut checked.maximum_depth),
                    ScanField::DirectCalls => Some(&mut checked.direct_calls),
                    ScanField::Iterations => Some(&mut checked.iterations),
                    ScanField::CurrentClosures => Some(&mut checked.current_closures),
                    ScanField::CurrentClosureWork => Some(&mut checked.current_closure_work),
                    ScanField::Structure => None,
                };
                if let Some(slot) = slot
                    && let Some(changed) = i64::try_from(*slot)
                        .ok()
                        .and_then(|value| value.checked_add(delta))
                        .and_then(|value| usize::try_from(value).ok())
                {
                    *slot = changed;
                }
            }
            (run, view)
        })
    }

    pub(super) fn child_ordinal(
        run: Option<usize>,
        owner: DefId,
        node: MonoCatId,
        ordinal: usize,
    ) -> usize {
        STATE.with(|state| match state.borrow().hook {
            Some(Hook::Alias {
                run: target,
                owner: selected,
                parent,
                instead,
                with,
            }) if run == Some(target)
                && selected == owner
                && parent == node
                && ordinal == instead =>
            {
                with
            }
            _ => ordinal,
        })
    }

    /// A skipped child is consumed without a lookup, push or visit, once.
    pub(super) fn child_step(run: Option<usize>, owner: DefId, top: Frame) -> Frame {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            match state.hook {
                Some(Hook::Skip {
                    run: target,
                    owner: selected,
                    parent,
                    step,
                }) if !state.skipped
                    && run == Some(target)
                    && selected == owner
                    && top.node == parent
                    && top.next == step
                    && top.next < top.children =>
                {
                    state.skipped = true;
                    Frame {
                        next: top.next + 1,
                        ..top
                    }
                }
                _ => top,
            }
        })
    }
}
