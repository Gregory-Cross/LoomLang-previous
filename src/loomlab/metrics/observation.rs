use crate::loomlab::fingerprint::{StableMetricSnapshotHash, StableRepresentationHash};
use crate::loomlab::metrics::{MetricAvailability, MetricKey};
use serde::Serialize;
use std::cmp::Ordering;
use std::num::NonZeroU64;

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

    pub fn cmp_value(self, other: Self) -> Ordering {
        (u128::from(self.numerator) * u128::from(other.denominator))
            .cmp(&(u128::from(other.numerator) * u128::from(self.denominator)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExactRegret {
    pub excess_cost: u64,
    pub optimal_cost: NonZeroU64,
}

impl ExactRegret {
    pub fn new(tour_cost: u64, optimal_cost: u64) -> Option<Self> {
        Some(Self {
            excess_cost: tour_cost.checked_sub(optimal_cost)?,
            optimal_cost: NonZeroU64::new(optimal_cost)?,
        })
    }

    pub fn cmp_value(self, other: Self) -> Ordering {
        (u128::from(self.excess_cost) * u128::from(other.optimal_cost.get()))
            .cmp(&(u128::from(other.excess_cost) * u128::from(self.optimal_cost.get())))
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
    #[error("metric {metric:?} declares {observed:?}, but its definition requires {expected:?}")]
    AvailabilityMismatch {
        metric: MetricKey,
        expected: MetricAvailability,
        observed: MetricAvailability,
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
            let availability = observation.metric.availability();
            if !availability.deployable() {
                return Err(MetricBundleError::NonDeployable {
                    metric: observation.metric,
                    availability,
                });
            }
            if observation.availability != availability {
                return Err(MetricBundleError::AvailabilityMismatch {
                    metric: observation.metric,
                    expected: availability,
                    observed: observation.availability,
                });
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;
    use crate::loomlab::fingerprint::semantic_identity;

    #[test]
    fn deployable_bundle_rejects_retagged_oracle_key() {
        let representation =
            StableRepresentationHash(semantic_identity("test.representation", "l0033-f05"));
        let make = |metric, availability| {
            MetricBundle::new(vec![MetricObservation {
                metric,
                availability,
                representation,
                value: ExactMetricValue::Integer(3),
                deterministic_work: 1,
            }])
        };
        assert!(
            make(
                MetricKey::OptimalTourCost,
                MetricAvailability::OnlineDecisionTime
            )
            .validate_deployable()
            .is_err()
        );
        let keys = MetricKey::DEPLOYABLE.into_iter().chain([
            MetricKey::OptimalTourCost,
            MetricKey::HeuristicRegret,
            MetricKey::MstToOptRatio,
            MetricKey::DecisionRank,
        ]);
        for key in keys {
            for tag in [
                MetricAvailability::OnlineDecisionTime,
                MetricAvailability::OfflinePrecomputation,
                MetricAvailability::TrainingOnly,
                MetricAvailability::OracleOnly,
            ] {
                assert_eq!(
                    make(key, tag).validate_deployable().is_ok(),
                    tag == key.availability() && tag.deployable(),
                    "{key:?} / {tag:?}"
                );
            }
        }
        assert!(MetricBundle::new(vec![]).validate_deployable().is_ok());
    }
}
