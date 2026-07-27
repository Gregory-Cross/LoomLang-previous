use crate::loomlab::atomic_metric::{
    ActionPreorder, AdmissibleActionRanker, AdmissibleEdge, CanonicalEdgeId, DecisionContext,
    DecisionWorkQuote, DecisionWorkReservation, RankError,
};
use crate::loomlab::fingerprint::{
    StableArtifactHash, StableCertificateHash, StableExecutorInstanceFingerprint,
    StableFingerprint, StableRepresentationSchemaFingerprint, StableStateFingerprint,
    semantic_identity, writer,
};
use crate::loomlab::metrics::{MetricAvailability, WorkUnits};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct MetricDefinitionId(pub StableFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct ExecutableMetricKernelId(pub StableFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AcquisitionScope {
    PerInstance,
    PerState,
    PerAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricFidelity {
    ExactLosslessRepresentation,
    ExactExecutorState,
    ExactSelectedRepresentative,
}

/// Implements `impl:LAB-ATOMIC-METRIC-CONTRACT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct MetricDefinition {
    pub id: MetricDefinitionId,
    /// Loom semantic schema identity. This is not a Loom `TypeId`.
    pub semantic_schema: StableRepresentationSchemaFingerprint,
    pub scope: AcquisitionScope,
    pub availability: MetricAvailability,
    pub fidelity: MetricFidelity,
    /// Rust implementation identity for the pilot kernel.
    pub kernel: ExecutableMetricKernelId,
    pub evidence: StableCertificateHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AtomicMetricKey {
    CandidateEdgeWeight,
    CandidateEdgeWeightRank,
    GapFromMinimumAdmissibleWeight,
    EndpointUIncidentWeightRank,
    EndpointVIncidentWeightRank,
}

impl AtomicMetricKey {
    pub const DISTANCE: [Self; 5] = [
        Self::CandidateEdgeWeight,
        Self::CandidateEdgeWeightRank,
        Self::GapFromMinimumAdmissibleWeight,
        Self::EndpointUIncidentWeightRank,
        Self::EndpointVIncidentWeightRank,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::CandidateEdgeWeight => "candidate_edge_weight",
            Self::CandidateEdgeWeightRank => "candidate_edge_weight_rank",
            Self::GapFromMinimumAdmissibleWeight => "gap_from_minimum_admissible_weight",
            Self::EndpointUIncidentWeightRank => "endpoint_u_incident_weight_rank",
            Self::EndpointVIncidentWeightRank => "endpoint_v_incident_weight_rank",
        }
    }

    pub fn definition(self) -> MetricDefinition {
        let name = self.name();
        MetricDefinition {
            id: MetricDefinitionId(semantic_identity("loom.lab.atomic.metric", name)),
            semantic_schema: StableRepresentationSchemaFingerprint(semantic_identity(
                "loom.lab.representation-schema",
                "SymmetricDistanceMatrix",
            )),
            scope: AcquisitionScope::PerAction,
            availability: MetricAvailability::OnlineDecisionTime,
            fidelity: MetricFidelity::ExactLosslessRepresentation,
            kernel: ExecutableMetricKernelId(semantic_identity(
                "loom.lab.atomic.metric-kernel",
                name,
            )),
            evidence: StableCertificateHash(semantic_identity(
                "loom.lab.atomic.metric-evidence",
                name,
            )),
        }
    }
}

/// Implements `impl:LAB-ATOMIC-EXACT-METRIC-CODOMAIN`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExactMetricValue {
    Boolean(bool),
    Unsigned(u64),
    Signed(i128),
    UnsignedPair {
        first: u64,
        second: u64,
    },
    Rank {
        strictly_better: u32,
        tied: u32,
        total: u32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct WorkReceipt {
    pub quoted: WorkUnits,
    pub actual: WorkUnits,
    pub cache_hit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricObservation {
    pub metric: MetricDefinitionId,
    pub value: ExactMetricValue,
    pub source_artifact: StableArtifactHash,
    pub state: StableStateFingerprint,
    pub action: CanonicalEdgeId,
    pub work: WorkReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricObservationBundle {
    pub observations: Box<[MetricObservation]>,
    pub work: WorkReceipt,
    pub stable_fingerprint: StableFingerprint,
}

impl MetricObservationBundle {
    pub fn observation(
        &self,
        metric: MetricDefinitionId,
        action: CanonicalEdgeId,
    ) -> Option<&MetricObservation> {
        self.observations
            .iter()
            .find(|observation| observation.metric == metric && observation.action == action)
    }

    pub fn semantic_values(&self) -> Vec<(MetricDefinitionId, CanonicalEdgeId, ExactMetricValue)> {
        self.observations
            .iter()
            .map(|observation| {
                (
                    observation.metric,
                    observation.action,
                    observation.value.clone(),
                )
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricRequest {
    metrics: Box<[AtomicMetricKey]>,
}

impl MetricRequest {
    pub fn new(mut metrics: Vec<AtomicMetricKey>) -> Result<Self, MetricAcquisitionError> {
        metrics.sort_unstable();
        if metrics.is_empty() || metrics.windows(2).any(|window| window[0] == window[1]) {
            return Err(MetricAcquisitionError::MalformedRequest);
        }
        Ok(Self {
            metrics: metrics.into_boxed_slice(),
        })
    }

    pub fn single(metric: AtomicMetricKey) -> Self {
        Self {
            metrics: Box::new([metric]),
        }
    }

    pub fn definitions(&self) -> impl Iterator<Item = MetricDefinition> + '_ {
        self.metrics
            .iter()
            .copied()
            .map(AtomicMetricKey::definition)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct MetricCacheKey {
    instance: StableExecutorInstanceFingerprint,
    state: StableStateFingerprint,
    metrics: Box<[MetricDefinitionId]>,
    actions: Box<[CanonicalEdgeId]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CachedMetricValues {
    observations: Box<[MetricObservation]>,
}

#[derive(Clone, Debug, Default)]
pub struct MetricObservationCache {
    enabled: bool,
    entries: BTreeMap<MetricCacheKey, CachedMetricValues>,
}

impl MetricObservationCache {
    pub fn enabled() -> Self {
        Self {
            enabled: true,
            entries: BTreeMap::new(),
        }
    }

    pub fn disabled() -> Self {
        Self::default()
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Clone, Debug)]
pub struct MetricAcquisitionEngine {
    cache: MetricObservationCache,
}

impl MetricAcquisitionEngine {
    pub fn new(cache: MetricObservationCache) -> Self {
        Self { cache }
    }

    pub fn cache_entry_count(&self) -> usize {
        self.cache.entry_count()
    }

    /// Read-only exact quote. Implements `impl:LAB-ATOMIC-METRIC-QUOTE`.
    pub fn quote(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        request: &MetricRequest,
    ) -> Result<DecisionWorkQuote, MetricAcquisitionError> {
        let key = cache_key(context, actions, request)?;
        let measurement_count = actions
            .len()
            .checked_mul(request.metrics.len())
            .and_then(|count| u64::try_from(count).ok())
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
        let metric_work = if self.cache.enabled && self.cache.entries.contains_key(&key) {
            WorkUnits(1)
        } else {
            quote_uncached_work(actions.len(), &request.metrics)?
        };
        Ok(DecisionWorkQuote {
            admissible_action_measurements: measurement_count,
            metric_work,
        })
    }

    /// Computes a complete candidate bundle without mutating the cache.
    /// Implements `impl:LAB-ATOMIC-METRIC-TRANSACTION`.
    pub fn begin(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        request: &MetricRequest,
        expected: DecisionWorkQuote,
    ) -> Result<MetricAcquisitionTransaction, MetricAcquisitionError> {
        let key = cache_key(context, actions, request)?;
        let exact_quote = self.quote(context, actions, request)?;
        if expected.admissible_action_measurements != exact_quote.admissible_action_measurements {
            return Err(MetricAcquisitionError::MeasurementWorkContractViolation {
                quoted: expected.admissible_action_measurements,
                actual: exact_quote.admissible_action_measurements,
            });
        }
        if let Some(cached) = self
            .cache
            .enabled
            .then(|| self.cache.entries.get(&key))
            .flatten()
        {
            if expected.metric_work != WorkUnits(1) {
                return Err(MetricAcquisitionError::MetricWorkContractViolation {
                    metric: None,
                    quoted: expected.metric_work,
                    actual: WorkUnits(1),
                });
            }
            let mut observations = cached.observations.clone();
            for observation in &mut observations {
                observation.work = WorkReceipt {
                    quoted: WorkUnits(0),
                    actual: WorkUnits(0),
                    cache_hit: true,
                };
            }
            let bundle = complete_bundle(
                observations,
                WorkReceipt {
                    quoted: WorkUnits(1),
                    actual: WorkUnits(1),
                    cache_hit: true,
                },
            );
            return Ok(MetricAcquisitionTransaction {
                bundle,
                cache_candidate: None,
            });
        }

        let observations = compute_distance_observations(context, actions, request)?;
        let actual = WorkUnits(
            observations
                .iter()
                .map(|observation| observation.work.actual.0)
                .try_fold(0_u64, u64::checked_add)
                .ok_or(MetricAcquisitionError::WorkOverflow)?,
        );
        if actual != expected.metric_work {
            return Err(MetricAcquisitionError::MetricWorkContractViolation {
                metric: request.metrics.first().map(|metric| metric.definition().id),
                quoted: expected.metric_work,
                actual,
            });
        }
        let cached = CachedMetricValues {
            observations: observations.clone().into_boxed_slice(),
        };
        let bundle = complete_bundle(
            observations.into_boxed_slice(),
            WorkReceipt {
                quoted: expected.metric_work,
                actual,
                cache_hit: false,
            },
        );
        Ok(MetricAcquisitionTransaction {
            bundle,
            cache_candidate: self.cache.enabled.then_some((key, cached)),
        })
    }

    /// Publishes cache state only after the caller has successfully ranked the
    /// complete immutable bundle.
    pub fn commit(&mut self, transaction: MetricAcquisitionTransaction) -> MetricObservationBundle {
        if let Some((key, candidate)) = transaction.cache_candidate {
            self.cache.entries.insert(key, candidate);
        }
        transaction.bundle
    }
}

pub struct MetricAcquisitionTransaction {
    bundle: MetricObservationBundle,
    cache_candidate: Option<(MetricCacheKey, CachedMetricValues)>,
}

impl MetricAcquisitionTransaction {
    pub fn bundle(&self) -> &MetricObservationBundle {
        &self.bundle
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MetricAcquisitionError {
    #[error("metric request is empty or contains duplicates")]
    MalformedRequest,
    #[error("metric acquisition work overflowed")]
    WorkOverflow,
    #[error("metric action set is empty, duplicated, or foreign to the current state")]
    MalformedActionSet,
    #[error("metric {metric:?} work contract mismatch: quoted {quoted:?}, actual {actual:?}")]
    MetricWorkContractViolation {
        metric: Option<MetricDefinitionId>,
        quoted: WorkUnits,
        actual: WorkUnits,
    },
    #[error("metric measurement contract mismatch: quoted {quoted}, actual {actual}")]
    MeasurementWorkContractViolation { quoted: u64, actual: u64 },
    #[error("metric kernel could not produce a complete exact observation bundle")]
    IncompleteBundle,
}

fn cache_key(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
) -> Result<MetricCacheKey, MetricAcquisitionError> {
    if actions.is_empty() {
        return Err(MetricAcquisitionError::MalformedActionSet);
    }
    let mut canonical_actions = actions.iter().map(|action| action.edge).collect::<Vec<_>>();
    canonical_actions.sort_unstable();
    if canonical_actions
        .windows(2)
        .any(|window| window[0] == window[1])
    {
        return Err(MetricAcquisitionError::MalformedActionSet);
    }
    Ok(MetricCacheKey {
        instance: context.instance.stable_fingerprint,
        state: context.state.stable_fingerprint,
        metrics: request
            .definitions()
            .map(|definition| definition.id)
            .collect(),
        actions: canonical_actions.into_boxed_slice(),
    })
}

fn quote_uncached_work(
    action_count: usize,
    metrics: &[AtomicMetricKey],
) -> Result<WorkUnits, MetricAcquisitionError> {
    let count = u64::try_from(action_count).map_err(|_| MetricAcquisitionError::WorkOverflow)?;
    let mut total = 0_u64;
    for metric in metrics {
        let per_action = match metric {
            AtomicMetricKey::CandidateEdgeWeight => 1,
            AtomicMetricKey::CandidateEdgeWeightRank
            | AtomicMetricKey::EndpointUIncidentWeightRank
            | AtomicMetricKey::EndpointVIncidentWeightRank => count,
            AtomicMetricKey::GapFromMinimumAdmissibleWeight => count.saturating_add(1),
        };
        total = total
            .checked_add(
                per_action
                    .checked_mul(count)
                    .ok_or(MetricAcquisitionError::WorkOverflow)?,
            )
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
    }
    Ok(WorkUnits(total))
}

/// Implements `impl:LAB-ATOMIC-DISTANCE-METRICS`.
fn compute_distance_observations(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
) -> Result<Vec<MetricObservation>, MetricAcquisitionError> {
    let mut canonical = actions.to_vec();
    canonical.sort_unstable_by_key(|action| action.edge);
    let mut observations = Vec::with_capacity(canonical.len() * request.metrics.len());
    for metric in &request.metrics {
        let definition = metric.definition();
        for action in &canonical {
            let (value, actual) = distance_value(context, &canonical, *metric, action.edge)?;
            observations.push(MetricObservation {
                metric: definition.id,
                value,
                source_artifact: context.instance.matrix.content_hash,
                state: context.state.stable_fingerprint,
                action: action.edge,
                work: WorkReceipt {
                    quoted: actual,
                    actual,
                    cache_hit: false,
                },
            });
        }
    }
    Ok(observations)
}

fn distance_value(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    metric: AtomicMetricKey,
    edge: CanonicalEdgeId,
) -> Result<(ExactMetricValue, WorkUnits), MetricAcquisitionError> {
    let weight = context
        .instance
        .edge_cost(edge)
        .ok_or(MetricAcquisitionError::MalformedActionSet)?;
    let value = match metric {
        AtomicMetricKey::CandidateEdgeWeight => (ExactMetricValue::Unsigned(weight), 1),
        AtomicMetricKey::CandidateEdgeWeightRank => {
            let rank = exact_rank(
                actions.iter().map(|action| {
                    context
                        .instance
                        .edge_cost(action.edge)
                        .expect("certified edge")
                }),
                weight,
            )?;
            (rank, actions.len() as u64)
        }
        AtomicMetricKey::GapFromMinimumAdmissibleWeight => {
            let minimum = actions
                .iter()
                .map(|action| {
                    context
                        .instance
                        .edge_cost(action.edge)
                        .expect("certified edge")
                })
                .min()
                .ok_or(MetricAcquisitionError::MalformedActionSet)?;
            (
                ExactMetricValue::Unsigned(weight - minimum),
                actions.len() as u64 + 1,
            )
        }
        AtomicMetricKey::EndpointUIncidentWeightRank => {
            let rank = exact_rank(
                actions
                    .iter()
                    .filter(|action| {
                        action.edge.left == edge.left || action.edge.right == edge.left
                    })
                    .map(|action| {
                        context
                            .instance
                            .edge_cost(action.edge)
                            .expect("certified edge")
                    }),
                weight,
            )?;
            (rank, actions.len() as u64)
        }
        AtomicMetricKey::EndpointVIncidentWeightRank => {
            let rank = exact_rank(
                actions
                    .iter()
                    .filter(|action| {
                        action.edge.left == edge.right || action.edge.right == edge.right
                    })
                    .map(|action| {
                        context
                            .instance
                            .edge_cost(action.edge)
                            .expect("certified edge")
                    }),
                weight,
            )?;
            (rank, actions.len() as u64)
        }
    };
    Ok((value.0, WorkUnits(value.1)))
}

fn exact_rank(
    values: impl Iterator<Item = u64>,
    target: u64,
) -> Result<ExactMetricValue, MetricAcquisitionError> {
    let mut strictly_better = 0_u32;
    let mut tied = 0_u32;
    let mut total = 0_u32;
    for value in values {
        total = total
            .checked_add(1)
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
        if value < target {
            strictly_better += 1;
        } else if value == target {
            tied += 1;
        }
    }
    if tied == 0 {
        return Err(MetricAcquisitionError::IncompleteBundle);
    }
    Ok(ExactMetricValue::Rank {
        strictly_better,
        tied,
        total,
    })
}

fn complete_bundle(
    observations: Box<[MetricObservation]>,
    work: WorkReceipt,
) -> MetricObservationBundle {
    let mut hash = writer("loom.lab.atomic.metric-observation-bundle");
    hash.write_len(observations.len());
    for observation in &observations {
        observation.metric.0.write_canonical(&mut hash);
        hash.write_u32(u32::from(observation.action.left));
        hash.write_u32(u32::from(observation.action.right));
        hash.write_str(&format!("{:?}", observation.value));
        observation.source_artifact.0.write_canonical(&mut hash);
        observation.state.0.write_canonical(&mut hash);
    }
    MetricObservationBundle {
        observations,
        work,
        stable_fingerprint: hash.finish(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricDirection {
    Minimize,
    Maximize,
}

fn preorder_for_single_metric(
    actions: &[AdmissibleEdge],
    bundle: &MetricObservationBundle,
    metric: MetricDefinitionId,
    direction: MetricDirection,
) -> Result<ActionPreorder, MetricAcquisitionError> {
    let mut ranked = actions
        .iter()
        .copied()
        .map(|action| {
            bundle
                .observation(metric, action.edge)
                .map(|observation| (observation.value.clone(), action))
                .ok_or(MetricAcquisitionError::IncompleteBundle)
        })
        .collect::<Result<Vec<_>, _>>()?;
    ranked.sort_unstable_by(|(left_value, left_action), (right_value, right_action)| {
        let order = left_value.cmp(right_value);
        let order = match direction {
            MetricDirection::Minimize => order,
            MetricDirection::Maximize => order.reverse(),
        };
        order.then_with(|| left_action.edge.cmp(&right_action.edge))
    });
    let mut tiers: Vec<Vec<AdmissibleEdge>> = Vec::new();
    let mut previous: Option<ExactMetricValue> = None;
    for (value, action) in ranked {
        if previous.as_ref() != Some(&value) {
            tiers.push(Vec::new());
            previous = Some(value);
        }
        tiers.last_mut().expect("new tier").push(action);
    }
    Ok(ActionPreorder { tiers })
}

/// Metric-kernel validation fixture only. It is not registered as a policy.
/// Implements `impl:LAB-ATOMIC-SINGLE-METRIC-FIXTURE`.
#[cfg(test)]
pub struct SingleMetricRanker {
    metric: AtomicMetricKey,
    direction: MetricDirection,
    engine: std::cell::RefCell<MetricAcquisitionEngine>,
    last_bundle: std::cell::RefCell<Option<MetricObservationBundle>>,
}

#[cfg(test)]
impl SingleMetricRanker {
    pub fn new(
        metric: AtomicMetricKey,
        direction: MetricDirection,
        cache: MetricObservationCache,
    ) -> Self {
        Self {
            metric,
            direction,
            engine: std::cell::RefCell::new(MetricAcquisitionEngine::new(cache)),
            last_bundle: std::cell::RefCell::new(None),
        }
    }

    pub fn cache_entry_count(&self) -> usize {
        self.engine.borrow().cache_entry_count()
    }

    pub fn last_bundle(&self) -> Option<MetricObservationBundle> {
        self.last_bundle.borrow().clone()
    }
}

#[cfg(test)]
impl AdmissibleActionRanker for SingleMetricRanker {
    fn quote(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        self.engine
            .borrow()
            .quote(context, actions, &MetricRequest::single(self.metric))
            .map_err(|_| RankError::Unavailable)
    }

    fn rank(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        let request = MetricRequest::single(self.metric);
        let quote = self
            .engine
            .borrow()
            .quote(context, actions, &request)
            .map_err(|_| RankError::Unavailable)?;
        reservation.record_action_measurements(quote.admissible_action_measurements)?;
        reservation.consume_metric_work(quote.metric_work)?;
        let transaction = self
            .engine
            .borrow()
            .begin(context, actions, &request, quote)
            .map_err(|error| match error {
                MetricAcquisitionError::MetricWorkContractViolation { .. } => {
                    RankError::MetricWorkContractViolation
                }
                MetricAcquisitionError::MeasurementWorkContractViolation { .. } => {
                    RankError::ActionMeasurementContractViolation
                }
                _ => RankError::Unavailable,
            })?;
        let preorder = preorder_for_single_metric(
            actions,
            transaction.bundle(),
            self.metric.definition().id,
            self.direction,
        )
        .map_err(|_| RankError::Unavailable)?;
        let bundle = self.engine.borrow_mut().commit(transaction);
        *self.last_bundle.borrow_mut() = Some(bundle);
        Ok(preorder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        AvailableRepresentationBundle, ExecutorBudget, ExecutorConfig, ExecutorOutcome,
        PartialTourState, TspExecutorInstance, admissible_actions, execute_single_trajectory,
    };
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;

    fn instance() -> TspExecutorInstance {
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([1, 1, 4, 2, 4, 3]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "distance-metrics")),
        })
        .unwrap()
    }

    fn context<'a>(
        instance: &'a TspExecutorInstance,
        state: &'a PartialTourState,
        representations: &'a AvailableRepresentationBundle,
    ) -> DecisionContext<'a> {
        DecisionContext {
            instance,
            state,
            representations,
        }
    }

    #[test]
    fn distance_observations_are_exact_and_preserve_rank_ties() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let request = MetricRequest::new(AtomicMetricKey::DISTANCE.to_vec()).unwrap();
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let transaction = engine.begin(&context, &actions, &request, quote).unwrap();
        assert_eq!(transaction.bundle().observations.len(), actions.len() * 5);
        let rank = transaction
            .bundle()
            .observation(
                AtomicMetricKey::CandidateEdgeWeightRank.definition().id,
                CanonicalEdgeId::new(0, 1).unwrap(),
            )
            .unwrap();
        assert_eq!(
            rank.value,
            ExactMetricValue::Rank {
                strictly_better: 0,
                tied: 2,
                total: 6,
            }
        );
        assert_eq!(transaction.bundle().work.quoted, quote.metric_work);
        assert_eq!(transaction.bundle().work.actual, quote.metric_work);
    }

    #[test]
    fn permuting_admissible_inputs_does_not_change_distance_observations() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let mut reversed = actions.to_vec();
        reversed.reverse();
        let request = MetricRequest::new(AtomicMetricKey::DISTANCE.to_vec()).unwrap();
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let first_quote = engine.quote(&context, &actions, &request).unwrap();
        let first = engine
            .begin(&context, &actions, &request, first_quote)
            .unwrap();
        let second_quote = engine.quote(&context, &reversed, &request).unwrap();
        let second = engine
            .begin(&context, &reversed, &request, second_quote)
            .unwrap();
        assert_eq!(
            first.bundle().semantic_values(),
            second.bundle().semantic_values()
        );
        assert_eq!(
            first.bundle().stable_fingerprint,
            second.bundle().stable_fingerprint
        );
    }

    #[test]
    fn cache_transactions_publish_only_after_commit_and_preserve_values() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::single(AtomicMetricKey::CandidateEdgeWeight);
        let mut cached = MetricAcquisitionEngine::new(MetricObservationCache::enabled());
        let uncached = MetricAcquisitionEngine::new(MetricObservationCache::disabled());

        let quote = cached.quote(&context, &actions, &request).unwrap();
        let candidate = cached.begin(&context, &actions, &request, quote).unwrap();
        assert_eq!(cached.cache_entry_count(), 0);
        let expected_values = candidate.bundle().semantic_values();
        cached.commit(candidate);
        assert_eq!(cached.cache_entry_count(), 1);

        let hit_quote = cached.quote(&context, &actions, &request).unwrap();
        assert_eq!(hit_quote.metric_work, WorkUnits(1));
        let hit = cached
            .begin(&context, &actions, &request, hit_quote)
            .unwrap();
        let no_cache_quote = uncached.quote(&context, &actions, &request).unwrap();
        let no_cache = uncached
            .begin(&context, &actions, &request, no_cache_quote)
            .unwrap();
        assert_eq!(hit.bundle().semantic_values(), expected_values);
        assert_eq!(
            hit.bundle().semantic_values(),
            no_cache.bundle().semantic_values()
        );
    }

    #[test]
    fn atomic_budget_failure_executes_no_kernel_and_publishes_no_cache() {
        let ranker = SingleMetricRanker::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
            MetricObservationCache::enabled(),
        );
        let outcome = execute_single_trajectory(
            &instance(),
            &AvailableRepresentationBundle::default(),
            &ranker,
            ExecutorConfig {
                budget: ExecutorBudget {
                    max_metric_work: WorkUnits(0),
                    ..ExecutorBudget::default()
                },
                ..ExecutorConfig::default()
            },
        );
        assert!(matches!(outcome, ExecutorOutcome::BudgetExhausted { .. }));
        assert_eq!(ranker.cache_entry_count(), 0);
        assert!(ranker.last_bundle().is_none());
    }

    #[test]
    fn underquoted_distance_kernel_fails_before_cache_publication() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::single(AtomicMetricKey::CandidateEdgeWeightRank);
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::enabled());
        let mut quote = engine.quote(&context, &actions, &request).unwrap();
        quote.metric_work.0 -= 1;
        assert!(matches!(
            engine.begin(&context, &actions, &request, quote),
            Err(MetricAcquisitionError::MetricWorkContractViolation { .. })
        ));
        assert_eq!(engine.cache_entry_count(), 0);
    }

    #[test]
    fn single_metric_fixture_preserves_ties_and_canonical_order_is_executor_only() {
        let ranker = SingleMetricRanker::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
            MetricObservationCache::disabled(),
        );
        let outcome = execute_single_trajectory(
            &instance(),
            &AvailableRepresentationBundle::default(),
            &ranker,
            ExecutorConfig::default(),
        );
        let ExecutorOutcome::Completed { trace, .. } = outcome else {
            panic!("single distance metric must complete")
        };
        assert_eq!(trace.entries[0].action_preorder.tiers[0].len(), 2);
        assert_eq!(
            trace.entries[0].selected_action,
            CanonicalEdgeId::new(0, 1).unwrap()
        );
    }
}
