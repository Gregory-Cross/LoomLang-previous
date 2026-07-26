use serde::Serialize;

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
