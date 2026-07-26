use crate::loomlab::fingerprint::{StableMetricSnapshotHash, StableRepresentationHash};
use crate::loomlab::metrics::{MetricAvailability, MetricKey};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ExactRatio {
    pub numerator: u64,
    pub denominator: u64,
}

impl ExactRatio {
    pub fn new(numerator: u64, denominator: u64) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let divisor = gcd(numerator, denominator);
        Some(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }
}

fn gcd(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left.max(1)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExactMetricValue {
    Integer(u64),
    SignedInteger(i64),
    Ratio(ExactRatio),
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricObservation {
    pub metric: MetricKey,
    pub availability: MetricAvailability,
    pub representation: StableRepresentationHash,
    pub value: ExactMetricValue,
    pub deterministic_work: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MetricBundleError {
    #[error("policy-facing metric {metric:?} is {availability:?}")]
    NonDeployable {
        metric: MetricKey,
        availability: MetricAvailability,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricBundle {
    pub observations: Box<[MetricObservation]>,
    pub stable_hash: StableMetricSnapshotHash,
}

impl MetricBundle {
    pub fn new(mut observations: Vec<MetricObservation>) -> Self {
        observations.sort_unstable_by_key(|observation| observation.metric);
        let mut writer = crate::loomlab::fingerprint::writer("loom.lab.metric-snapshot");
        writer.write_len(observations.len());
        for observation in &observations {
            observation
                .metric
                .stable_identity()
                .write_canonical(&mut writer);
            observation.representation.0.write_canonical(&mut writer);
            writer.write_str(&format!("{:?}", observation.value));
            writer.write_u64(observation.deterministic_work);
        }
        Self {
            observations: observations.into_boxed_slice(),
            stable_hash: StableMetricSnapshotHash(writer.finish()),
        }
    }

    /// Implements `impl:LAB-METRIC-AVAILABILITY-VALIDATOR`.
    pub fn validate_deployable(&self) -> Result<(), MetricBundleError> {
        for observation in &self.observations {
            if !observation.availability.deployable() {
                return Err(MetricBundleError::NonDeployable {
                    metric: observation.metric,
                    availability: observation.availability,
                });
            }
        }
        Ok(())
    }
}
