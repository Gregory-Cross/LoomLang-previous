use serde::Serialize;

use crate::loomlab::metrics::MetricKey;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct WorkUnits(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AcquisitionCost {
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub allocations: u64,
    pub peak_bytes: u64,
}

impl AcquisitionCost {
    pub fn deterministic_total(self) -> u64 {
        self.representation_work
            .0
            .saturating_add(self.metric_work.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReuseScope {
    PerInstanceRepresentation,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricAcquisitionReport {
    pub metric: MetricKey,
    pub source_representation: String,
    pub construction_work_charged: WorkUnits,
    pub metric_work_charged: WorkUnits,
    pub reused_existing_representation: bool,
    pub reuse_scope: ReuseScope,
}
