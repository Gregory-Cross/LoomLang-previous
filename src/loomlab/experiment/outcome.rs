use crate::loomlab::metrics::{ExactRatio, WorkUnits};
use crate::loomlab::tsp::TspDecisionOperator;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionOutcome {
    pub operator: TspDecisionOperator,
    pub tour: Box<[u16]>,
    pub tour_cost: u64,
    pub optimality_gap: ExactRatio,
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub decision_work: WorkUnits,
    pub allocations: u64,
    pub peak_bytes: u64,
    pub elapsed_nanos: Option<u128>,
}

impl DecisionOutcome {
    pub fn quality_first_key(&self) -> (u64, u64, u64, TspDecisionOperator) {
        (
            self.tour_cost,
            self.representation_work
                .0
                .saturating_add(self.metric_work.0)
                .saturating_add(self.decision_work.0),
            self.allocations,
            self.operator,
        )
    }
}
