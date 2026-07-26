use crate::loomlab::fingerprint::{StableExperimentHash, StableRepresentationGraphHash};
use crate::loomlab::ids::{
    DecisionOperatorId, DecisionStateId, MetricSnapshotId, ProblemInstanceId,
};
use crate::loomlab::metrics::{AcquisitionCost, ExactRatio, WorkUnits};
use serde::Serialize;

use super::DecisionOutcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EvaluationProfile {
    QualityFirst,
    QualitySubjectToWorkBudget { max_total_work: WorkUnits },
    MinimizeWorkSubjectToQuality { max_approximation_ratio: ExactRatio },
    Pareto,
    DeploymentUtility { profile_version: u32 },
}

#[derive(Clone, Debug)]
pub struct DecisionExperiment {
    pub instance: ProblemInstanceId,
    pub representation_graph_hash: StableRepresentationGraphHash,
    pub decision_state: DecisionStateId,
    pub metric_snapshot: MetricSnapshotId,
    pub alternatives: Box<[DecisionOperatorId]>,
    pub selected: DecisionOperatorId,
    pub outcomes: Box<[DecisionOutcome]>,
    pub acquisition_cost: AcquisitionCost,
    pub experiment_hash: StableExperimentHash,
    pub elapsed_nanos: Option<u128>,
}
