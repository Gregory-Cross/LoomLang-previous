//! Test-only enumeration of a co-live raw-A subset. No budget counters are read.
//! Transfer/join/clone temporaries, source checker, path indexes, pending queue,
//! identity sessions and finalization are omitted: this is only a lower bound.

use super::*;
use std::cell::RefCell;

#[derive(Clone, Copy, Default)]
struct Counts {
    state_rows: usize,
    tree_nodes: usize,
    closed_arms: usize,
    closed_elements: usize,
    invocation_rows: usize,
}

impl Counts {
    fn total(self) -> usize {
        [
            self.state_rows,
            self.tree_nodes,
            self.closed_arms,
            self.closed_elements,
            self.invocation_rows,
        ]
        .into_iter()
        .try_fold(0usize, usize::checked_add)
        .expect("IR record sum")
    }

    fn knowledge(&mut self, value: &OriginKnowledgeState) {
        if let OriginKnowledgeState::Closed(arms) = value {
            self.closed_arms = self.closed_arms.checked_add(arms.len()).expect("IR arms");
            for origins in arms.values() {
                self.closed_elements = self
                    .closed_elements
                    .checked_add(origins.len())
                    .expect("IR elements");
            }
        }
    }

    fn tree(&mut self, value: &OriginFlowTree) {
        self.tree_nodes = self.tree_nodes.checked_add(1).expect("IR trees");
        match value {
            OriginFlowTree::Callable { knowledge, .. } => self.knowledge(knowledge),
            OriginFlowTree::Product(fields) | OriginFlowTree::Sum(fields) => {
                for field in fields.iter() {
                    self.tree(field);
                }
            }
            OriginFlowTree::NonCallable => {}
        }
    }
}

#[derive(Default)]
struct Observation {
    peak: Counts,
    samples: usize,
}

thread_local! {
    static CURRENT: RefCell<Option<Observation>> = const { RefCell::new(None) };
}

pub(super) fn measure<T>(run: impl FnOnce() -> T) -> (T, serde_json::Value) {
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            CURRENT.with(|state| {
                state.borrow_mut().take();
            });
        }
    }
    CURRENT.with(|state| {
        let mut state = state.borrow_mut();
        assert!(state.is_none(), "IR probe cannot nest");
        *state = Some(Observation::default());
    });
    let _clear = Clear;
    let result = run();
    let observed = CURRENT.with(|state| state.borrow_mut().take().expect("IR observation"));
    let peak = observed.peak;
    (
        result,
        serde_json::json!({
            "samples": observed.samples,
            "retained_records_lower_bound": peak.total(),
            "state_rows": peak.state_rows,
            "tree_nodes": peak.tree_nodes,
            "closed_arms": peak.closed_arms,
            "closed_elements": peak.closed_elements,
            "invocation_rows": peak.invocation_rows,
        }),
    )
}

pub(super) fn sample(
    states: &BTreeMap<Vec<u16>, OriginOccurrenceState>,
    traversals: &BTreeMap<(DefId, Vec<u16>), RawOriginInvocation>,
    ordinary: &BTreeMap<(DefId, Vec<u16>), RawOrdinaryOriginInvocation>,
) {
    if !CURRENT.with(|state| state.borrow().is_some()) {
        return;
    }
    let mut counts = Counts {
        state_rows: states.len(),
        invocation_rows: traversals
            .len()
            .checked_add(ordinary.len())
            .expect("IR invocation rows"),
        ..Counts::default()
    };
    for state in states.values() {
        if let Some(input) = &state.input {
            counts.tree(input);
        }
        if let Some(output) = &state.output {
            counts.tree(output);
        }
    }
    for invocation in traversals.values() {
        counts.knowledge(&invocation.candidates);
    }
    for invocation in ordinary.values() {
        counts.knowledge(&invocation.candidates);
    }
    CURRENT.with(|state| {
        let mut state = state.borrow_mut();
        let observed = state.as_mut().expect("IR enabled throughout sample");
        observed.samples = observed.samples.checked_add(1).expect("IR samples");
        // Keep one real co-live snapshot, never a sum of unrelated maxima.
        if counts.total() > observed.peak.total() {
            observed.peak = counts;
        }
    });
}
