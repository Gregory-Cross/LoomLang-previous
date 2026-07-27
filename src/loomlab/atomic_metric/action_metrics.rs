#[cfg(test)]
use crate::loomlab::atomic_metric::{
    ActionPreorder, AdmissibleActionRanker, DecisionWorkReservation, RankError,
};
use crate::loomlab::atomic_metric::{
    AdmissibleEdge, CanonicalEdgeId, DecisionContext, DecisionWorkQuote,
};
use crate::loomlab::fingerprint::{
    SemanticStateFingerprint, StableArtifactHash, StableCertificateHash,
    StableExecutorInstanceFingerprint, StableFingerprint, StableRepresentationSchemaFingerprint,
    StableStateFingerprint, semantic_identity, writer,
};
use crate::loomlab::metrics::{MetricAvailability, WorkUnits};
use serde::Serialize;
use std::cmp::Ordering;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionMetricSymmetry {
    UndirectedEndpointInvariant,
    DirectedEdgeEquivariant,
    CanonicalSerializationDependent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum RepresentationDependence {
    RepresentationInvariant,
    SelectedRepresentative {
        schema: StableRepresentationSchemaFingerprint,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricDeploymentStatus {
    Deployable,
    ResearchOnly,
}

/// Executable semantic registration contract for an action metric.
/// Implements `impl:LAB-ATOMIC-METRIC-SYMMETRY-CONTRACT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct MetricSemanticContract {
    pub symmetry: ActionMetricSymmetry,
    pub representation_dependence: RepresentationDependence,
    pub deployment: MetricDeploymentStatus,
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
    pub semantic_contract: MetricSemanticContract,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AtomicMetricKey {
    CandidateEdgeWeight,
    CandidateEdgeWeightRank,
    GapFromMinimumAdmissibleWeight,
    EndpointUIncidentWeightRank,
    EndpointVIncidentWeightRank,
    EndpointIncidentRankBest,
    EndpointIncidentRankWorst,
    EndpointIncidentExcessBest,
    EndpointIncidentExcessWorst,
    EndpointDegreePairBefore,
    EndpointTotalSlackAfter,
    SmallerComponentSizeBefore,
    LargerComponentSizeBefore,
    MergedComponentSizeAfter,
    ComponentSizeImbalanceBefore,
    FinalCycleClosure,
    CandidateIsSelectedMstEdge,
    SelectedMstPathHopCount,
    SelectedMstPathWeight,
    MaximumSelectedMstEdgeOnPath,
    SelectedMstReplacementSlack,
}

impl AtomicMetricKey {
    pub const DISTANCE: [Self; 9] = [
        Self::CandidateEdgeWeight,
        Self::CandidateEdgeWeightRank,
        Self::GapFromMinimumAdmissibleWeight,
        Self::EndpointUIncidentWeightRank,
        Self::EndpointVIncidentWeightRank,
        Self::EndpointIncidentRankBest,
        Self::EndpointIncidentRankWorst,
        Self::EndpointIncidentExcessBest,
        Self::EndpointIncidentExcessWorst,
    ];

    pub const PARTIAL_STATE: [Self; 7] = [
        Self::EndpointDegreePairBefore,
        Self::EndpointTotalSlackAfter,
        Self::SmallerComponentSizeBefore,
        Self::LargerComponentSizeBefore,
        Self::MergedComponentSizeAfter,
        Self::ComponentSizeImbalanceBefore,
        Self::FinalCycleClosure,
    ];

    pub const SELECTED_MST: [Self; 5] = [
        Self::CandidateIsSelectedMstEdge,
        Self::SelectedMstPathHopCount,
        Self::SelectedMstPathWeight,
        Self::MaximumSelectedMstEdgeOnPath,
        Self::SelectedMstReplacementSlack,
    ];

    pub const ALL: [Self; 21] = [
        Self::CandidateEdgeWeight,
        Self::CandidateEdgeWeightRank,
        Self::GapFromMinimumAdmissibleWeight,
        Self::EndpointUIncidentWeightRank,
        Self::EndpointVIncidentWeightRank,
        Self::EndpointIncidentRankBest,
        Self::EndpointIncidentRankWorst,
        Self::EndpointIncidentExcessBest,
        Self::EndpointIncidentExcessWorst,
        Self::EndpointDegreePairBefore,
        Self::EndpointTotalSlackAfter,
        Self::SmallerComponentSizeBefore,
        Self::LargerComponentSizeBefore,
        Self::MergedComponentSizeAfter,
        Self::ComponentSizeImbalanceBefore,
        Self::FinalCycleClosure,
        Self::CandidateIsSelectedMstEdge,
        Self::SelectedMstPathHopCount,
        Self::SelectedMstPathWeight,
        Self::MaximumSelectedMstEdgeOnPath,
        Self::SelectedMstReplacementSlack,
    ];

    /// Frozen B2/B2.5 intervention vocabulary retained for historical report replay.
    pub const B25_HISTORICAL: [Self; 17] = [
        Self::CandidateEdgeWeight,
        Self::CandidateEdgeWeightRank,
        Self::GapFromMinimumAdmissibleWeight,
        Self::EndpointUIncidentWeightRank,
        Self::EndpointVIncidentWeightRank,
        Self::EndpointDegreePairBefore,
        Self::EndpointTotalSlackAfter,
        Self::SmallerComponentSizeBefore,
        Self::LargerComponentSizeBefore,
        Self::MergedComponentSizeAfter,
        Self::ComponentSizeImbalanceBefore,
        Self::FinalCycleClosure,
        Self::CandidateIsSelectedMstEdge,
        Self::SelectedMstPathHopCount,
        Self::SelectedMstPathWeight,
        Self::MaximumSelectedMstEdgeOnPath,
        Self::SelectedMstReplacementSlack,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::CandidateEdgeWeight => "candidate_edge_weight",
            Self::CandidateEdgeWeightRank => "candidate_edge_weight_rank",
            Self::GapFromMinimumAdmissibleWeight => "gap_from_minimum_admissible_weight",
            Self::EndpointUIncidentWeightRank => "endpoint_u_incident_weight_rank",
            Self::EndpointVIncidentWeightRank => "endpoint_v_incident_weight_rank",
            Self::EndpointIncidentRankBest => "endpoint_incident_rank_best",
            Self::EndpointIncidentRankWorst => "endpoint_incident_rank_worst",
            Self::EndpointIncidentExcessBest => "endpoint_incident_excess_best",
            Self::EndpointIncidentExcessWorst => "endpoint_incident_excess_worst",
            Self::EndpointDegreePairBefore => "endpoint_degree_pair_before",
            Self::EndpointTotalSlackAfter => "endpoint_total_slack_after",
            Self::SmallerComponentSizeBefore => "smaller_component_size_before",
            Self::LargerComponentSizeBefore => "larger_component_size_before",
            Self::MergedComponentSizeAfter => "merged_component_size_after",
            Self::ComponentSizeImbalanceBefore => "component_size_imbalance_before",
            Self::FinalCycleClosure => "final_cycle_closure",
            Self::CandidateIsSelectedMstEdge => "candidate_is_selected_mst_edge",
            Self::SelectedMstPathHopCount => "selected_mst_path_hop_count",
            Self::SelectedMstPathWeight => "selected_mst_path_weight",
            Self::MaximumSelectedMstEdgeOnPath => "maximum_selected_mst_edge_on_path",
            Self::SelectedMstReplacementSlack => "selected_mst_replacement_slack",
        }
    }

    pub fn definition(self) -> MetricDefinition {
        let name = self.name();
        let state_metric = Self::PARTIAL_STATE.contains(&self);
        let selected_mst_metric = Self::SELECTED_MST.contains(&self);
        let semantic_schema = StableRepresentationSchemaFingerprint(semantic_identity(
            "loom.lab.representation-schema",
            if state_metric {
                "PartialTourForestComponentPartition"
            } else if selected_mst_metric {
                "DeterministicSelectedMinimumSpanningTree"
            } else {
                "SymmetricDistanceMatrix"
            },
        ));
        let serialization_dependent = matches!(
            self,
            Self::EndpointUIncidentWeightRank | Self::EndpointVIncidentWeightRank
        );
        MetricDefinition {
            id: MetricDefinitionId(semantic_identity("loom.lab.atomic.metric", name)),
            semantic_schema,
            scope: AcquisitionScope::PerAction,
            availability: MetricAvailability::OnlineDecisionTime,
            fidelity: if state_metric {
                MetricFidelity::ExactExecutorState
            } else if selected_mst_metric {
                MetricFidelity::ExactSelectedRepresentative
            } else {
                MetricFidelity::ExactLosslessRepresentation
            },
            kernel: ExecutableMetricKernelId(semantic_identity(
                "loom.lab.atomic.metric-kernel",
                name,
            )),
            evidence: StableCertificateHash(semantic_identity(
                "loom.lab.atomic.metric-evidence",
                name,
            )),
            semantic_contract: MetricSemanticContract {
                symmetry: if serialization_dependent {
                    ActionMetricSymmetry::CanonicalSerializationDependent
                } else {
                    ActionMetricSymmetry::UndirectedEndpointInvariant
                },
                representation_dependence: if selected_mst_metric {
                    RepresentationDependence::SelectedRepresentative {
                        schema: semantic_schema,
                    }
                } else {
                    RepresentationDependence::RepresentationInvariant
                },
                deployment: if serialization_dependent {
                    MetricDeploymentStatus::ResearchOnly
                } else {
                    MetricDeploymentStatus::Deployable
                },
            },
        }
    }

    pub fn is_deployable(self) -> bool {
        self.definition().semantic_contract.deployment == MetricDeploymentStatus::Deployable
    }
}

/// Implements `impl:LAB-ATOMIC-EXACT-METRIC-CODOMAIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ExactIncidentRankInterval {
    pub lower_numerator: u32,
    pub upper_numerator: u32,
    pub denominator: u32,
}

impl ExactIncidentRankInterval {
    pub fn new(
        lower_numerator: u32,
        upper_numerator: u32,
        denominator: u32,
    ) -> Result<Self, MetricAcquisitionError> {
        if denominator == 0 || lower_numerator > upper_numerator || upper_numerator > denominator {
            return Err(MetricAcquisitionError::IncompleteBundle);
        }
        let divisor = gcd(gcd(lower_numerator, upper_numerator), denominator).max(1);
        Ok(Self {
            lower_numerator: lower_numerator / divisor,
            upper_numerator: upper_numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    fn compare_fraction(
        left_numerator: u32,
        left_denominator: u32,
        right_numerator: u32,
        right_denominator: u32,
    ) -> Ordering {
        let left = u128::from(left_numerator) * u128::from(right_denominator);
        let right = u128::from(right_numerator) * u128::from(left_denominator);
        left.cmp(&right)
    }
}

const fn gcd(mut left: u32, mut right: u32) -> u32 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

impl Ord for ExactIncidentRankInterval {
    fn cmp(&self, other: &Self) -> Ordering {
        Self::compare_fraction(
            self.lower_numerator,
            self.denominator,
            other.lower_numerator,
            other.denominator,
        )
        .then_with(|| {
            Self::compare_fraction(
                self.upper_numerator,
                self.denominator,
                other.upper_numerator,
                other.denominator,
            )
        })
        .then_with(|| self.lower_numerator.cmp(&other.lower_numerator))
        .then_with(|| self.upper_numerator.cmp(&other.upper_numerator))
        .then_with(|| self.denominator.cmp(&other.denominator))
    }
}

impl PartialOrd for ExactIncidentRankInterval {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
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
    IncidentRankInterval(ExactIncidentRankInterval),
}

impl ExactMetricValue {
    fn variant_order(&self) -> u8 {
        match self {
            Self::Boolean(_) => 0,
            Self::Unsigned(_) => 1,
            Self::Signed(_) => 2,
            Self::UnsignedPair { .. } => 3,
            Self::Rank { .. } => 4,
            Self::IncidentRankInterval(_) => 5,
        }
    }
}

impl Ord for ExactMetricValue {
    fn cmp(&self, other: &Self) -> Ordering {
        self.variant_order()
            .cmp(&other.variant_order())
            .then_with(|| match (self, other) {
                (Self::Boolean(left), Self::Boolean(right)) => left.cmp(right),
                (Self::Unsigned(left), Self::Unsigned(right)) => left.cmp(right),
                (Self::Signed(left), Self::Signed(right)) => left.cmp(right),
                (
                    Self::UnsignedPair {
                        first: left_first,
                        second: left_second,
                    },
                    Self::UnsignedPair {
                        first: right_first,
                        second: right_second,
                    },
                ) => (left_first, left_second).cmp(&(right_first, right_second)),
                (
                    Self::Rank {
                        strictly_better: left_better,
                        tied: left_tied,
                        total: left_total,
                    },
                    Self::Rank {
                        strictly_better: right_better,
                        tied: right_tied,
                        total: right_total,
                    },
                ) => (left_better, left_tied, left_total).cmp(&(
                    right_better,
                    right_tied,
                    right_total,
                )),
                (Self::IncidentRankInterval(left), Self::IncidentRankInterval(right)) => {
                    left.cmp(right)
                }
                _ => Ordering::Equal,
            })
    }
}

impl PartialOrd for ExactMetricValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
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
    state: SemanticStateFingerprint,
    metrics: Box<[MetricDefinitionId]>,
    actions: Box<[CanonicalEdgeId]>,
    selected_mst: Option<StableArtifactHash>,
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

    /// Exact cold-cache kernel quote used by B3r before a derived
    /// representation has been constructed. This deliberately excludes
    /// representation acquisition; the policy-local acquisition session
    /// quotes and reserves that work separately.
    pub(crate) fn quote_uncached(
        context: &DecisionContext<'_>,
        action_count: usize,
        request: &MetricRequest,
    ) -> Result<DecisionWorkQuote, MetricAcquisitionError> {
        if action_count == 0 {
            return Err(MetricAcquisitionError::MalformedActionSet);
        }
        let measurements = action_count
            .checked_mul(request.metrics.len())
            .and_then(|count| u64::try_from(count).ok())
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
        Ok(DecisionWorkQuote {
            admissible_action_measurements: measurements,
            metric_work: quote_uncached_work_for_context(context, action_count, &request.metrics)?,
        })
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
            quote_uncached_work_for_context(context, actions.len(), &request.metrics)?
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

        let (observations, actual) = compute_observations(context, actions, request)?;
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
    #[error("selected-MST metric requires an admitted deterministic selected MST")]
    MissingSelectedMst,
    #[error("selected MST belongs to a different executor instance")]
    SelectedMstInstanceMismatch,
    #[error("selected-MST replacement slack violated the MST minimum property")]
    SelectedMstMinimumPropertyViolation,
}

fn cache_key(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
) -> Result<MetricCacheKey, MetricAcquisitionError> {
    super::executor::validate_state_shape(context.instance, context.state)
        .map_err(|_| MetricAcquisitionError::MalformedActionSet)?;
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
        state: context.state.semantic_fingerprint,
        metrics: request
            .definitions()
            .map(|definition| definition.id)
            .collect(),
        actions: canonical_actions.into_boxed_slice(),
        selected_mst: request
            .metrics
            .iter()
            .any(|metric| AtomicMetricKey::SELECTED_MST.contains(metric))
            .then(|| {
                context
                    .representations
                    .selected_mst
                    .as_ref()
                    .ok_or(MetricAcquisitionError::MissingSelectedMst)
                    .and_then(|selected| {
                        (selected.instance == context.instance.stable_fingerprint)
                            .then_some(selected.provenance.artifact_fingerprint)
                            .ok_or(MetricAcquisitionError::SelectedMstInstanceMismatch)
                    })
            })
            .transpose()?,
    })
}

fn quote_uncached_work_for_context(
    context: &DecisionContext<'_>,
    action_count: usize,
    metrics: &[AtomicMetricKey],
) -> Result<WorkUnits, MetricAcquisitionError> {
    let count = u64::try_from(action_count).map_err(|_| MetricAcquisitionError::WorkOverflow)?;
    let city_count = u64::try_from(context.instance.city_count())
        .map_err(|_| MetricAcquisitionError::WorkOverflow)?;
    let mut total = 0_u64;
    let symmetric_rank_requested = metrics.iter().any(|metric| {
        matches!(
            metric,
            AtomicMetricKey::EndpointIncidentRankBest | AtomicMetricKey::EndpointIncidentRankWorst
        )
    });
    let endpoint_excess_requested = metrics.iter().any(|metric| {
        matches!(
            metric,
            AtomicMetricKey::EndpointIncidentExcessBest
                | AtomicMetricKey::EndpointIncidentExcessWorst
        )
    });
    if symmetric_rank_requested {
        total = total
            .checked_add(
                count
                    .checked_mul(
                        count
                            .checked_add(4)
                            .ok_or(MetricAcquisitionError::WorkOverflow)?,
                    )
                    .ok_or(MetricAcquisitionError::WorkOverflow)?,
            )
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
    }
    if endpoint_excess_requested {
        total = total
            .checked_add(
                count
                    .checked_mul(3)
                    .ok_or(MetricAcquisitionError::WorkOverflow)?,
            )
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
    }
    for metric in metrics {
        let per_action = match metric {
            AtomicMetricKey::CandidateEdgeWeight => 1,
            AtomicMetricKey::CandidateEdgeWeightRank
            | AtomicMetricKey::EndpointUIncidentWeightRank
            | AtomicMetricKey::EndpointVIncidentWeightRank => count,
            AtomicMetricKey::EndpointIncidentRankBest
            | AtomicMetricKey::EndpointIncidentRankWorst => 1,
            AtomicMetricKey::EndpointIncidentExcessBest
            | AtomicMetricKey::EndpointIncidentExcessWorst => 6,
            AtomicMetricKey::GapFromMinimumAdmissibleWeight => count.saturating_add(1),
            AtomicMetricKey::EndpointDegreePairBefore => 3,
            AtomicMetricKey::EndpointTotalSlackAfter => 4,
            AtomicMetricKey::SmallerComponentSizeBefore
            | AtomicMetricKey::LargerComponentSizeBefore => city_count
                .checked_mul(2)
                .ok_or(MetricAcquisitionError::WorkOverflow)?,
            AtomicMetricKey::MergedComponentSizeAfter
            | AtomicMetricKey::ComponentSizeImbalanceBefore => city_count
                .checked_mul(2)
                .and_then(|work| work.checked_add(1))
                .ok_or(MetricAcquisitionError::WorkOverflow)?,
            AtomicMetricKey::FinalCycleClosure => 1,
            AtomicMetricKey::CandidateIsSelectedMstEdge
            | AtomicMetricKey::SelectedMstPathHopCount
            | AtomicMetricKey::SelectedMstPathWeight
            | AtomicMetricKey::MaximumSelectedMstEdgeOnPath => 1,
            AtomicMetricKey::SelectedMstReplacementSlack => 3,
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
fn compute_observations(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
) -> Result<(Vec<MetricObservation>, WorkUnits), MetricAcquisitionError> {
    let mut canonical = actions.to_vec();
    canonical.sort_unstable_by_key(|action| action.edge);
    let rank_summary = request
        .metrics
        .iter()
        .any(|metric| {
            matches!(
                metric,
                AtomicMetricKey::EndpointIncidentRankBest
                    | AtomicMetricKey::EndpointIncidentRankWorst
            )
        })
        .then(|| EndpointRankSummary::build(context, &canonical))
        .transpose()?;
    let incident_summary = request
        .metrics
        .iter()
        .any(|metric| {
            matches!(
                metric,
                AtomicMetricKey::EndpointIncidentExcessBest
                    | AtomicMetricKey::EndpointIncidentExcessWorst
            )
        })
        .then(|| EndpointIncidentSummary::build(context, &canonical))
        .transpose()?;
    let mut observations = Vec::with_capacity(canonical.len() * request.metrics.len());
    let mut total_actual = rank_summary.as_ref().map_or(0, |summary| summary.work.0);
    total_actual = total_actual
        .checked_add(
            incident_summary
                .as_ref()
                .map_or(0, |summary| summary.work.0),
        )
        .ok_or(MetricAcquisitionError::WorkOverflow)?;
    for metric in &request.metrics {
        let definition = metric.definition();
        for action in &canonical {
            let (value, actual, source_artifact) =
                if AtomicMetricKey::PARTIAL_STATE.contains(metric) {
                    let (value, work) = state_value(context, *metric, action.edge)?;
                    (
                        value,
                        work,
                        StableArtifactHash(context.state.stable_fingerprint.0),
                    )
                } else if AtomicMetricKey::SELECTED_MST.contains(metric) {
                    selected_mst_value(context, *metric, action.edge)?
                } else {
                    let (value, work) = distance_value(
                        context,
                        &canonical,
                        rank_summary.as_ref(),
                        incident_summary.as_ref(),
                        *metric,
                        action.edge,
                    )?;
                    (value, work, context.instance.matrix.content_hash)
                };
            total_actual = total_actual
                .checked_add(actual.0)
                .ok_or(MetricAcquisitionError::WorkOverflow)?;
            observations.push(MetricObservation {
                metric: definition.id,
                value,
                source_artifact,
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
    Ok((observations, WorkUnits(total_actual)))
}

/// One-pass, per-state endpoint minimums shared by both exact excess metrics.
/// Implements `impl:LAB-ATOMIC-ENDPOINT-SYMMETRIC-METRICS`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointIncidentSummary {
    pub minimum_admissible_weight: Box<[Option<u64>]>,
    work: WorkUnits,
}

impl EndpointIncidentSummary {
    pub(crate) fn build(
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<Self, MetricAcquisitionError> {
        let mut minimum_admissible_weight = vec![None::<u64>; context.instance.city_count()];
        let mut work = 0_u64;
        for action in actions {
            let weight = context
                .instance
                .edge_cost(action.edge)
                .ok_or(MetricAcquisitionError::MalformedActionSet)?;
            work = work
                .checked_add(3)
                .ok_or(MetricAcquisitionError::WorkOverflow)?;
            for endpoint in [action.edge.left, action.edge.right] {
                let entry = &mut minimum_admissible_weight[usize::from(endpoint)];
                *entry = Some(entry.map_or(weight, |current| current.min(weight)));
            }
        }
        Ok(Self {
            minimum_admissible_weight: minimum_admissible_weight.into_boxed_slice(),
            work: WorkUnits(work),
        })
    }
}

pub(crate) fn symmetric_endpoint_value_from_roles(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    incident_summary: &EndpointIncidentSummary,
    metric: AtomicMetricKey,
    left: u16,
    right: u16,
    weight: u64,
) -> Result<ExactMetricValue, MetricAcquisitionError> {
    match metric {
        AtomicMetricKey::EndpointIncidentRankBest | AtomicMetricKey::EndpointIncidentRankWorst => {
            let (left_rank, right_rank) =
                exact_endpoint_rank_intervals(context, actions, left, right, weight)?;
            Ok(ExactMetricValue::IncidentRankInterval(
                if metric == AtomicMetricKey::EndpointIncidentRankBest {
                    left_rank.min(right_rank)
                } else {
                    left_rank.max(right_rank)
                },
            ))
        }
        AtomicMetricKey::EndpointIncidentExcessBest
        | AtomicMetricKey::EndpointIncidentExcessWorst => {
            let minimum = |endpoint: u16| {
                incident_summary
                    .minimum_admissible_weight
                    .get(usize::from(endpoint))
                    .copied()
                    .flatten()
                    .ok_or(MetricAcquisitionError::IncompleteBundle)
            };
            let left_excess = weight
                .checked_sub(minimum(left)?)
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let right_excess = weight
                .checked_sub(minimum(right)?)
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            Ok(ExactMetricValue::Unsigned(
                if metric == AtomicMetricKey::EndpointIncidentExcessBest {
                    left_excess.min(right_excess)
                } else {
                    left_excess.max(right_excess)
                },
            ))
        }
        _ => Err(MetricAcquisitionError::IncompleteBundle),
    }
}

#[derive(Clone, Debug)]
struct EndpointRankSummary {
    values: BTreeMap<CanonicalEdgeId, (ExactIncidentRankInterval, ExactIncidentRankInterval)>,
    work: WorkUnits,
}

impl EndpointRankSummary {
    fn build(
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<Self, MetricAcquisitionError> {
        let mut values = BTreeMap::new();
        let mut work = 0_u64;
        for action in actions {
            let weight = context
                .instance
                .edge_cost(action.edge)
                .ok_or(MetricAcquisitionError::MalformedActionSet)?;
            let (left, right) = exact_endpoint_rank_intervals(
                context,
                actions,
                action.edge.left,
                action.edge.right,
                weight,
            )?;
            work = work
                .checked_add(actions.len() as u64 + 4)
                .ok_or(MetricAcquisitionError::WorkOverflow)?;
            values.insert(action.edge, (left, right));
        }
        Ok(Self {
            values,
            work: WorkUnits(work),
        })
    }
}

/// Implements `impl:LAB-ATOMIC-SELECTED-MST-METRICS`.
fn selected_mst_value(
    context: &DecisionContext<'_>,
    metric: AtomicMetricKey,
    edge: CanonicalEdgeId,
) -> Result<(ExactMetricValue, WorkUnits, StableArtifactHash), MetricAcquisitionError> {
    let selected = context
        .representations
        .selected_mst
        .as_ref()
        .ok_or(MetricAcquisitionError::MissingSelectedMst)?;
    if selected.instance != context.instance.stable_fingerprint {
        return Err(MetricAcquisitionError::SelectedMstInstanceMismatch);
    }
    let selected_edge = *selected
        .paths
        .selected_edge
        .get(edge.left, edge.right)
        .ok_or(MetricAcquisitionError::MalformedActionSet)?;
    let hops = *selected
        .paths
        .path_hops
        .get(edge.left, edge.right)
        .ok_or(MetricAcquisitionError::MalformedActionSet)?;
    let path_weight = *selected
        .paths
        .path_weight
        .get(edge.left, edge.right)
        .ok_or(MetricAcquisitionError::MalformedActionSet)?;
    let maximum = *selected
        .paths
        .maximum_edge_weight
        .get(edge.left, edge.right)
        .ok_or(MetricAcquisitionError::MalformedActionSet)?;
    let (value, work) = match metric {
        AtomicMetricKey::CandidateIsSelectedMstEdge => {
            (ExactMetricValue::Boolean(selected_edge), WorkUnits(1))
        }
        AtomicMetricKey::SelectedMstPathHopCount => {
            (ExactMetricValue::Unsigned(u64::from(hops)), WorkUnits(1))
        }
        AtomicMetricKey::SelectedMstPathWeight => {
            (ExactMetricValue::Unsigned(path_weight), WorkUnits(1))
        }
        AtomicMetricKey::MaximumSelectedMstEdgeOnPath => {
            (ExactMetricValue::Unsigned(maximum), WorkUnits(1))
        }
        AtomicMetricKey::SelectedMstReplacementSlack => {
            let candidate_weight = context
                .instance
                .edge_cost(edge)
                .ok_or(MetricAcquisitionError::MalformedActionSet)?;
            let slack = candidate_weight
                .checked_sub(maximum)
                .ok_or(MetricAcquisitionError::SelectedMstMinimumPropertyViolation)?;
            (ExactMetricValue::Unsigned(slack), WorkUnits(3))
        }
        _ => return Err(MetricAcquisitionError::IncompleteBundle),
    };
    Ok((value, work, selected.provenance.artifact_fingerprint))
}

/// Implements `impl:LAB-ATOMIC-PARTIAL-STATE-METRICS`.
fn state_value(
    context: &DecisionContext<'_>,
    metric: AtomicMetricKey,
    edge: CanonicalEdgeId,
) -> Result<(ExactMetricValue, WorkUnits), MetricAcquisitionError> {
    state_value_for_vertices(context, metric, edge.left, edge.right)
}

fn state_value_for_vertices(
    context: &DecisionContext<'_>,
    metric: AtomicMetricKey,
    left: u16,
    right: u16,
) -> Result<(ExactMetricValue, WorkUnits), MetricAcquisitionError> {
    let left_index = usize::from(left);
    let right_index = usize::from(right);
    if left_index >= context.instance.city_count()
        || right_index >= context.instance.city_count()
        || left_index == right_index
    {
        return Err(MetricAcquisitionError::MalformedActionSet);
    }
    let left_degree = u64::from(context.state.degrees.0[left_index]);
    let right_degree = u64::from(context.state.degrees.0[right_index]);
    let (minimum_degree, maximum_degree) = if left_degree <= right_degree {
        (left_degree, right_degree)
    } else {
        (right_degree, left_degree)
    };
    let left_component = context.state.components.0[left_index];
    let right_component = context.state.components.0[right_index];
    let mut left_size = 0_u64;
    let mut right_size = 0_u64;
    for component in context.state.components.0.iter().copied() {
        left_size += u64::from(component == left_component);
        right_size += u64::from(component == right_component);
    }
    let (smaller, larger) = if left_size <= right_size {
        (left_size, right_size)
    } else {
        (right_size, left_size)
    };
    let city_count = context.instance.city_count() as u64;
    let scan_work = city_count
        .checked_mul(2)
        .ok_or(MetricAcquisitionError::WorkOverflow)?;
    match metric {
        AtomicMetricKey::EndpointDegreePairBefore => Ok((
            ExactMetricValue::UnsignedPair {
                first: minimum_degree,
                second: maximum_degree,
            },
            WorkUnits(3),
        )),
        AtomicMetricKey::EndpointTotalSlackAfter => Ok((
            ExactMetricValue::Unsigned(
                2_u64
                    .checked_sub(left_degree + right_degree)
                    .ok_or(MetricAcquisitionError::MalformedActionSet)?,
            ),
            WorkUnits(4),
        )),
        AtomicMetricKey::SmallerComponentSizeBefore => {
            Ok((ExactMetricValue::Unsigned(smaller), WorkUnits(scan_work)))
        }
        AtomicMetricKey::LargerComponentSizeBefore => {
            Ok((ExactMetricValue::Unsigned(larger), WorkUnits(scan_work)))
        }
        AtomicMetricKey::MergedComponentSizeAfter => Ok((
            ExactMetricValue::Unsigned(if left_component == right_component {
                left_size
            } else {
                left_size + right_size
            }),
            WorkUnits(scan_work + 1),
        )),
        AtomicMetricKey::ComponentSizeImbalanceBefore => Ok((
            ExactMetricValue::Unsigned(larger - smaller),
            WorkUnits(scan_work + 1),
        )),
        AtomicMetricKey::FinalCycleClosure => Ok((
            ExactMetricValue::Boolean(left_component == right_component),
            WorkUnits(1),
        )),
        _ => Err(MetricAcquisitionError::IncompleteBundle),
    }
}

fn distance_value(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    rank_summary: Option<&EndpointRankSummary>,
    incident_summary: Option<&EndpointIncidentSummary>,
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
        AtomicMetricKey::EndpointIncidentRankBest | AtomicMetricKey::EndpointIncidentRankWorst => {
            let (left, right) = rank_summary
                .and_then(|summary| summary.values.get(&edge))
                .copied()
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let value = if metric == AtomicMetricKey::EndpointIncidentRankBest {
                left.min(right)
            } else {
                left.max(right)
            };
            (ExactMetricValue::IncidentRankInterval(value), 1)
        }
        AtomicMetricKey::EndpointIncidentExcessBest
        | AtomicMetricKey::EndpointIncidentExcessWorst => {
            let summary = incident_summary.ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let left_minimum = summary
                .minimum_admissible_weight
                .get(usize::from(edge.left))
                .copied()
                .flatten()
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let right_minimum = summary
                .minimum_admissible_weight
                .get(usize::from(edge.right))
                .copied()
                .flatten()
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let left_excess = weight
                .checked_sub(left_minimum)
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let right_excess = weight
                .checked_sub(right_minimum)
                .ok_or(MetricAcquisitionError::IncompleteBundle)?;
            let value = if metric == AtomicMetricKey::EndpointIncidentExcessBest {
                left_excess.min(right_excess)
            } else {
                left_excess.max(right_excess)
            };
            (ExactMetricValue::Unsigned(value), 6)
        }
        _ => return Err(MetricAcquisitionError::IncompleteBundle),
    };
    Ok((value.0, WorkUnits(value.1)))
}

#[derive(Clone, Copy, Debug, Default)]
struct RankCounts {
    strictly_better: u32,
    tied: u32,
    total: u32,
}

impl RankCounts {
    fn observe(&mut self, value: u64, target: u64) -> Result<(), MetricAcquisitionError> {
        self.total = self
            .total
            .checked_add(1)
            .ok_or(MetricAcquisitionError::WorkOverflow)?;
        if value < target {
            self.strictly_better = self
                .strictly_better
                .checked_add(1)
                .ok_or(MetricAcquisitionError::WorkOverflow)?;
        } else if value == target {
            self.tied = self
                .tied
                .checked_add(1)
                .ok_or(MetricAcquisitionError::WorkOverflow)?;
        }
        Ok(())
    }

    fn interval(self) -> Result<ExactIncidentRankInterval, MetricAcquisitionError> {
        if self.tied == 0 {
            return Err(MetricAcquisitionError::IncompleteBundle);
        }
        ExactIncidentRankInterval::new(
            self.strictly_better,
            self.strictly_better
                .checked_add(self.tied)
                .ok_or(MetricAcquisitionError::WorkOverflow)?,
            self.total,
        )
    }
}

fn exact_endpoint_rank_intervals(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    left: u16,
    right: u16,
    target: u64,
) -> Result<(ExactIncidentRankInterval, ExactIncidentRankInterval), MetricAcquisitionError> {
    let mut left_rank = RankCounts::default();
    let mut right_rank = RankCounts::default();
    for action in actions {
        let weight = context
            .instance
            .edge_cost(action.edge)
            .ok_or(MetricAcquisitionError::MalformedActionSet)?;
        if action.edge.left == left || action.edge.right == left {
            left_rank.observe(weight, target)?;
        }
        if action.edge.left == right || action.edge.right == right {
            right_rank.observe(weight, target)?;
        }
    }
    Ok((left_rank.interval()?, right_rank.interval()?))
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub enum MetricDirection {
    Minimize,
    Maximize,
}

#[cfg(test)]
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
        AvailableRepresentationBundle, DeterministicSelectedMinimumSpanningTree, ExecutorBudget,
        ExecutorConfig, ExecutorOutcome, PartialTourState, TspExecutorInstance, admissible_actions,
        execute_single_trajectory,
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

    fn representations_with_selected_mst(
        instance: &TspExecutorInstance,
    ) -> AvailableRepresentationBundle {
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(instance).unwrap();
        AvailableRepresentationBundle::default().with_selected_mst(selected)
    }

    #[test]
    fn endpoint_serialization_metrics_are_research_only_without_identity_changes() {
        for metric in [
            AtomicMetricKey::EndpointUIncidentWeightRank,
            AtomicMetricKey::EndpointVIncidentWeightRank,
        ] {
            let definition = metric.definition();
            assert_eq!(
                definition.id,
                MetricDefinitionId(semantic_identity("loom.lab.atomic.metric", metric.name()))
            );
            assert_eq!(
                definition.semantic_contract.symmetry,
                ActionMetricSymmetry::CanonicalSerializationDependent
            );
            assert_eq!(
                definition.semantic_contract.deployment,
                MetricDeploymentStatus::ResearchOnly
            );
            assert!(!metric.is_deployable());
        }
    }

    #[test]
    fn deployable_undirected_metrics_have_executable_symmetry_contracts() {
        for metric in AtomicMetricKey::ALL {
            if matches!(
                metric,
                AtomicMetricKey::EndpointUIncidentWeightRank
                    | AtomicMetricKey::EndpointVIncidentWeightRank
            ) {
                continue;
            }
            let definition = metric.definition();
            assert_eq!(
                definition.semantic_contract.symmetry,
                ActionMetricSymmetry::UndirectedEndpointInvariant
            );
            assert_eq!(
                definition.semantic_contract.deployment,
                MetricDeploymentStatus::Deployable
            );
            assert!(metric.is_deployable());
        }
    }

    #[test]
    fn exact_rank_interval_compares_tie_width_without_floating_point() {
        let unique_best = ExactIncidentRankInterval::new(0, 1, 20).unwrap();
        let broad_tie = ExactIncidentRankInterval::new(0, 20, 20).unwrap();
        assert!(unique_best < broad_tie);
        assert_eq!(
            ExactIncidentRankInterval::new(1, 2, 4).unwrap(),
            ExactIncidentRankInterval::new(2, 4, 8).unwrap(),
            "equal rational intervals have one canonical serialization"
        );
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
        assert_eq!(transaction.bundle().observations.len(), actions.len() * 9);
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
    fn symmetric_endpoint_metrics_are_exact_and_share_state_summaries() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let metrics = [
            AtomicMetricKey::EndpointIncidentRankBest,
            AtomicMetricKey::EndpointIncidentRankWorst,
            AtomicMetricKey::EndpointIncidentExcessBest,
            AtomicMetricKey::EndpointIncidentExcessWorst,
        ];
        let request = MetricRequest::new(metrics.to_vec()).unwrap();
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let transaction = engine.begin(&context, &actions, &request, quote).unwrap();
        assert_eq!(quote.metric_work, WorkUnits(162));
        assert_eq!(transaction.bundle().work.actual, quote.metric_work);
        let edge = CanonicalEdgeId::new(0, 1).unwrap();
        assert_eq!(
            transaction
                .bundle()
                .observation(
                    AtomicMetricKey::EndpointIncidentRankBest.definition().id,
                    edge
                )
                .unwrap()
                .value,
            ExactMetricValue::IncidentRankInterval(
                ExactIncidentRankInterval::new(0, 1, 3).unwrap()
            )
        );
        assert_eq!(
            transaction
                .bundle()
                .observation(
                    AtomicMetricKey::EndpointIncidentRankWorst.definition().id,
                    edge
                )
                .unwrap()
                .value,
            ExactMetricValue::IncidentRankInterval(
                ExactIncidentRankInterval::new(0, 2, 3).unwrap()
            )
        );
        let unequal_excess = CanonicalEdgeId::new(0, 3).unwrap();
        assert_eq!(
            transaction
                .bundle()
                .observation(
                    AtomicMetricKey::EndpointIncidentExcessBest.definition().id,
                    unequal_excess,
                )
                .unwrap()
                .value,
            ExactMetricValue::Unsigned(1)
        );
        assert_eq!(
            transaction
                .bundle()
                .observation(
                    AtomicMetricKey::EndpointIncidentExcessWorst.definition().id,
                    unequal_excess,
                )
                .unwrap()
                .value,
            ExactMetricValue::Unsigned(3)
        );
    }

    #[test]
    fn symmetric_endpoint_aggregation_is_invariant_under_role_swap() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let edge = CanonicalEdgeId::new(0, 3).unwrap();
        let weight = instance.edge_cost(edge).unwrap();
        let forward =
            exact_endpoint_rank_intervals(&context, &actions, edge.left, edge.right, weight)
                .unwrap();
        let reversed =
            exact_endpoint_rank_intervals(&context, &actions, edge.right, edge.left, weight)
                .unwrap();
        assert_eq!(forward, (reversed.1, reversed.0));
        assert_eq!(forward.0.min(forward.1), reversed.0.min(reversed.1));
        assert_eq!(forward.0.max(forward.1), reversed.0.max(reversed.1));
    }

    #[test]
    fn symmetric_endpoint_metric_cache_is_transactional_and_semantic() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::new(vec![
            AtomicMetricKey::EndpointIncidentExcessBest,
            AtomicMetricKey::EndpointIncidentExcessWorst,
        ])
        .unwrap();
        let mut engine = MetricAcquisitionEngine::new(MetricObservationCache::enabled());
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let transaction = engine.begin(&context, &actions, &request, quote).unwrap();
        let values = transaction.bundle().semantic_values();
        assert_eq!(engine.cache_entry_count(), 0);
        engine.commit(transaction);
        let hit_quote = engine.quote(&context, &actions, &request).unwrap();
        assert_eq!(hit_quote.metric_work, WorkUnits(1));
        let hit = engine
            .begin(&context, &actions, &request, hit_quote)
            .unwrap();
        assert!(hit.bundle().work.cache_hit);
        assert_eq!(hit.bundle().semantic_values(), values);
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

    fn one_edge_state(instance: &TspExecutorInstance) -> PartialTourState {
        let state = PartialTourState::initial(instance);
        let action = admissible_actions(instance, &state)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.edge == CanonicalEdgeId::new(0, 1).unwrap())
            .copied()
            .unwrap();
        crate::loomlab::atomic_metric::apply_transition(instance, state, action)
            .unwrap()
            .0
    }

    #[test]
    fn partial_state_observations_match_independent_recomputation_without_mutation() {
        let instance = instance();
        let state = one_edge_state(&instance);
        let original = state.clone();
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::new(AtomicMetricKey::PARTIAL_STATE.to_vec()).unwrap();
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let transaction = engine.begin(&context, &actions, &request, quote).unwrap();
        let edge = CanonicalEdgeId::new(1, 2).unwrap();
        let bundle = transaction.bundle();
        let value = |metric: AtomicMetricKey| {
            bundle
                .observation(metric.definition().id, edge)
                .unwrap()
                .value
                .clone()
        };
        assert_eq!(
            value(AtomicMetricKey::EndpointDegreePairBefore),
            ExactMetricValue::UnsignedPair {
                first: 0,
                second: 1,
            }
        );
        assert_eq!(
            value(AtomicMetricKey::EndpointTotalSlackAfter),
            ExactMetricValue::Unsigned(1)
        );
        assert_eq!(
            value(AtomicMetricKey::SmallerComponentSizeBefore),
            ExactMetricValue::Unsigned(1)
        );
        assert_eq!(
            value(AtomicMetricKey::LargerComponentSizeBefore),
            ExactMetricValue::Unsigned(2)
        );
        assert_eq!(
            value(AtomicMetricKey::MergedComponentSizeAfter),
            ExactMetricValue::Unsigned(3)
        );
        assert_eq!(
            value(AtomicMetricKey::ComponentSizeImbalanceBefore),
            ExactMetricValue::Unsigned(1)
        );
        assert_eq!(
            value(AtomicMetricKey::FinalCycleClosure),
            ExactMetricValue::Boolean(false)
        );
        assert_eq!(state, original);
        assert!(bundle.observations.iter().all(|observation| {
            observation.source_artifact == StableArtifactHash(state.stable_fingerprint.0)
        }));
    }

    #[test]
    fn partial_state_metrics_are_endpoint_order_invariant() {
        let instance = instance();
        let state = one_edge_state(&instance);
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        for metric in AtomicMetricKey::PARTIAL_STATE {
            assert_eq!(
                state_value_for_vertices(&context, metric, 1, 2).unwrap(),
                state_value_for_vertices(&context, metric, 2, 1).unwrap(),
                "metric {metric:?} must not depend on endpoint presentation"
            );
        }
    }

    #[test]
    fn partial_state_fingerprint_mismatch_fails_before_metric_execution() {
        let instance = instance();
        let mut state = one_edge_state(&instance);
        state.stable_fingerprint =
            StableStateFingerprint(semantic_identity("test.invalid-state", "forged"));
        let representations = AvailableRepresentationBundle::default();
        let context = context(&instance, &state, &representations);
        let actions: &[AdmissibleEdge] = &[];
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        assert_eq!(
            engine.quote(
                &context,
                actions,
                &MetricRequest::single(AtomicMetricKey::FinalCycleClosure)
            ),
            Err(MetricAcquisitionError::MalformedActionSet)
        );
    }

    #[test]
    fn equal_partial_states_produce_identical_exact_bundles() {
        let instance = instance();
        let state = one_edge_state(&instance);
        let equal_state = state.clone();
        let representations = AvailableRepresentationBundle::default();
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::new(AtomicMetricKey::PARTIAL_STATE.to_vec()).unwrap();
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let first_context = context(&instance, &state, &representations);
        let first_quote = engine.quote(&first_context, &actions, &request).unwrap();
        let first = engine
            .begin(&first_context, &actions, &request, first_quote)
            .unwrap();
        let second_context = context(&instance, &equal_state, &representations);
        let second_quote = engine.quote(&second_context, &actions, &request).unwrap();
        let second = engine
            .begin(&second_context, &actions, &request, second_quote)
            .unwrap();
        assert_eq!(first.bundle(), second.bundle());
    }

    #[test]
    fn selected_mst_metrics_are_exact_and_replacement_slack_is_nonnegative() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let representations = representations_with_selected_mst(&instance);
        let context = context(&instance, &state, &representations);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let request = MetricRequest::new(AtomicMetricKey::SELECTED_MST.to_vec()).unwrap();
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let transaction = engine.begin(&context, &actions, &request, quote).unwrap();
        let edge = CanonicalEdgeId::new(1, 3).unwrap();
        let value = |metric: AtomicMetricKey| {
            transaction
                .bundle()
                .observation(metric.definition().id, edge)
                .unwrap()
                .value
                .clone()
        };
        assert_eq!(
            value(AtomicMetricKey::CandidateIsSelectedMstEdge),
            ExactMetricValue::Boolean(false)
        );
        assert_eq!(
            value(AtomicMetricKey::SelectedMstPathHopCount),
            ExactMetricValue::Unsigned(3)
        );
        assert_eq!(
            value(AtomicMetricKey::SelectedMstPathWeight),
            ExactMetricValue::Unsigned(5)
        );
        assert_eq!(
            value(AtomicMetricKey::MaximumSelectedMstEdgeOnPath),
            ExactMetricValue::Unsigned(3)
        );
        assert_eq!(
            value(AtomicMetricKey::SelectedMstReplacementSlack),
            ExactMetricValue::Unsigned(1)
        );
        assert!(transaction.bundle().observations.iter().all(|observation| {
            observation.source_artifact
                == representations
                    .selected_mst
                    .as_ref()
                    .unwrap()
                    .provenance
                    .artifact_fingerprint
        }));
        assert!(
            transaction
                .bundle()
                .observations
                .iter()
                .filter(|observation| {
                    observation.metric
                        == AtomicMetricKey::SelectedMstReplacementSlack.definition().id
                })
                .all(|observation| matches!(observation.value, ExactMetricValue::Unsigned(_)))
        );
        assert_eq!(transaction.bundle().work.actual, quote.metric_work);
    }

    #[test]
    fn selected_mst_metrics_require_a_matching_admitted_artifact() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let actions = admissible_actions(&instance, &state).unwrap().actions;
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let missing = AvailableRepresentationBundle::default();
        let missing_context = context(&instance, &state, &missing);
        let request = MetricRequest::single(AtomicMetricKey::SelectedMstPathWeight);
        assert_eq!(
            engine.quote(&missing_context, &actions, &request),
            Err(MetricAcquisitionError::MissingSelectedMst)
        );

        let other = TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([2, 2, 5, 3, 5, 4]),
            content_hash: StableArtifactHash(semantic_identity(
                "test.matrix",
                "distance-metrics-other",
            )),
        })
        .unwrap();
        let foreign = representations_with_selected_mst(&other);
        let foreign_context = context(&instance, &state, &foreign);
        assert_eq!(
            engine.quote(&foreign_context, &actions, &request),
            Err(MetricAcquisitionError::SelectedMstInstanceMismatch)
        );
    }
}
