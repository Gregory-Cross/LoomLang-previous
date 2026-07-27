use crate::loomlab::atomic_metric::{
    AtomicMetricKey, AvailableRepresentationBundle, CanonicalEdgeId, DecisionContext,
    DeterministicSelectedMinimumSpanningTree, ExactMetricValue, MetricAcquisitionEngine,
    MetricDefinitionId, MetricDirection, MetricObservationBundle, MetricObservationCache,
    MetricRequest, PartialTourState, RepresentativeDependence, TspExecutorInstance,
    admissible_actions,
};
use crate::loomlab::experiment::{
    EdgeSupportAuditError, OracleEdgeSupportLabel, exact_optimal_edge_support,
};
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::tsp::{CorpusPartition, TspCorpusConfig, load_for_induction};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MetricAuditSpec {
    pub metric: AtomicMetricKey,
    pub direction: MetricDirection,
}

impl MetricAuditSpec {
    /// Descriptive audit orientations only; these are not registered policies.
    pub const fn for_metric(metric: AtomicMetricKey) -> Self {
        let direction = match metric {
            AtomicMetricKey::EndpointTotalSlackAfter
            | AtomicMetricKey::FinalCycleClosure
            | AtomicMetricKey::CandidateIsSelectedMstEdge => MetricDirection::Maximize,
            _ => MetricDirection::Minimize,
        };
        Self { metric, direction }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct EdgeSupportAlignment {
    pub required_in_top_tier: u64,
    pub required_observations: u64,
    pub excluded_in_bottom_tier: u64,
    pub excluded_observations: u64,
    pub correctly_ordered_support_pairs: u64,
    pub support_pairs_compared: u64,
    pub instances_with_no_metric_distinction: u64,
}

/// Evaluator-only descriptive report. It is never visible to Track B ranking.
/// Implements `impl:LAB-ATOMIC-METRIC-KERNEL-AUDIT`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricKernelAudit {
    pub metric: MetricDefinitionId,
    pub metric_name: &'static str,
    pub direction: MetricDirection,
    pub coverage: u32,
    pub missing_observations: u32,
    pub distinct_values: usize,
    pub selected_mst_representative_dependence: Option<RepresentativeDependence>,
    pub representation_construction_work: WorkUnits,
    pub total_quote_work: WorkUnits,
    pub total_actual_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub tied_top_tiers: u64,
    pub unique_top_tiers: u64,
    /// Evaluator-only comparison, never visible during execution.
    pub oracle_support_alignment: Option<EdgeSupportAlignment>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MetricKernelAuditError {
    #[error("discovery corpus access failed")]
    Corpus,
    #[error("executor instance or admissible action generation failed")]
    Executor,
    #[error("selected MST construction failed")]
    SelectedMst,
    #[error("metric acquisition contract failed")]
    Metric,
    #[error("exact evaluator edge support failed")]
    Oracle,
    #[error("metric audit arithmetic overflowed")]
    Overflow,
}

struct AuditAccumulator {
    audit: MetricKernelAudit,
    values: BTreeSet<ExactMetricValue>,
}

/// Audits one exact observation per initial-state admissible edge on the
/// discovery partition. The exact oracle labels remain inside this evaluator
/// module and never enter a decision context, metric definition, or cache key.
pub fn audit_discovery_metric_kernels(
    config: &TspCorpusConfig,
    specs: &[MetricAuditSpec],
) -> Result<Box<[MetricKernelAudit]>, MetricKernelAuditError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| MetricKernelAuditError::Corpus)?;
    let mut accumulators = specs
        .iter()
        .map(|spec| AuditAccumulator {
            audit: MetricKernelAudit {
                metric: spec.metric.definition().id,
                metric_name: spec.metric.name(),
                direction: spec.direction,
                coverage: 0,
                missing_observations: 0,
                distinct_values: 0,
                selected_mst_representative_dependence: AtomicMetricKey::SELECTED_MST
                    .contains(&spec.metric)
                    .then_some(RepresentativeDependence::DeterministicRepresentativeDependent),
                representation_construction_work: WorkUnits(0),
                total_quote_work: WorkUnits(0),
                total_actual_work: WorkUnits(0),
                cache_hits: 0,
                cache_misses: 0,
                tied_top_tiers: 0,
                unique_top_tiers: 0,
                oracle_support_alignment: Some(EdgeSupportAlignment::default()),
            },
            values: BTreeSet::new(),
        })
        .collect::<Vec<_>>();

    for corpus_instance in &corpus.instances {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| MetricKernelAuditError::Executor)?;
        let state = PartialTourState::initial(&instance);
        let actions = admissible_actions(&instance, &state)
            .map_err(|_| MetricKernelAuditError::Executor)?
            .actions;
        let selected_mst = DeterministicSelectedMinimumSpanningTree::current_prim(&instance)
            .map_err(|_| MetricKernelAuditError::SelectedMst)?;
        let selected_mst_work = selected_mst.construction_work;
        let representations =
            AvailableRepresentationBundle::default().with_selected_mst(selected_mst);
        let context = DecisionContext {
            instance: &instance,
            state: &state,
            representations: &representations,
        };
        let (support, _) = exact_optimal_edge_support(
            corpus_instance.problem_hash,
            &corpus_instance.instance.matrix,
        )
        .map_err(|_: EdgeSupportAuditError| MetricKernelAuditError::Oracle)?;
        let support_by_edge = support
            .labels
            .iter()
            .map(|entry| (entry.edge, entry.label))
            .collect::<BTreeMap<_, _>>();

        for (spec, accumulator) in specs.iter().zip(&mut accumulators) {
            if AtomicMetricKey::SELECTED_MST.contains(&spec.metric) {
                add_work(
                    &mut accumulator.audit.representation_construction_work,
                    selected_mst_work,
                )?;
            }
            let request = MetricRequest::single(spec.metric);
            let mut engine = MetricAcquisitionEngine::new(MetricObservationCache::enabled());
            let miss_quote = engine
                .quote(&context, &actions, &request)
                .map_err(|_| MetricKernelAuditError::Metric)?;
            let miss = engine
                .begin(&context, &actions, &request, miss_quote)
                .map_err(|_| MetricKernelAuditError::Metric)?;
            collect_bundle(
                accumulator,
                miss.bundle(),
                &actions,
                &support_by_edge,
                spec.direction,
            )?;
            add_work(
                &mut accumulator.audit.total_quote_work,
                miss_quote.metric_work,
            )?;
            add_work(
                &mut accumulator.audit.total_actual_work,
                miss.bundle().work.actual,
            )?;
            accumulator.audit.cache_misses += 1;
            engine.commit(miss);

            let hit_quote = engine
                .quote(&context, &actions, &request)
                .map_err(|_| MetricKernelAuditError::Metric)?;
            let hit = engine
                .begin(&context, &actions, &request, hit_quote)
                .map_err(|_| MetricKernelAuditError::Metric)?;
            if !hit.bundle().work.cache_hit {
                return Err(MetricKernelAuditError::Metric);
            }
            add_work(
                &mut accumulator.audit.total_quote_work,
                hit_quote.metric_work,
            )?;
            add_work(
                &mut accumulator.audit.total_actual_work,
                hit.bundle().work.actual,
            )?;
            accumulator.audit.cache_hits += 1;
        }
    }
    for accumulator in &mut accumulators {
        accumulator.audit.distinct_values = accumulator.values.len();
    }
    Ok(accumulators
        .into_iter()
        .map(|accumulator| accumulator.audit)
        .collect::<Vec<_>>()
        .into_boxed_slice())
}

fn collect_bundle(
    accumulator: &mut AuditAccumulator,
    bundle: &MetricObservationBundle,
    actions: &[crate::loomlab::atomic_metric::AdmissibleEdge],
    support: &BTreeMap<CanonicalEdgeId, OracleEdgeSupportLabel>,
    direction: MetricDirection,
) -> Result<(), MetricKernelAuditError> {
    let mut values = BTreeMap::new();
    for action in actions {
        let observation = bundle.observation(accumulator.audit.metric, action.edge);
        let Some(observation) = observation else {
            accumulator.audit.missing_observations = accumulator
                .audit
                .missing_observations
                .checked_add(1)
                .ok_or(MetricKernelAuditError::Overflow)?;
            continue;
        };
        accumulator.audit.coverage = accumulator
            .audit
            .coverage
            .checked_add(1)
            .ok_or(MetricKernelAuditError::Overflow)?;
        accumulator.values.insert(observation.value.clone());
        values.insert(action.edge, observation.value.clone());
    }
    if values.is_empty() {
        return Ok(());
    }
    let best = values.values().min().expect("nonempty");
    let worst = values.values().max().expect("nonempty");
    let (best, worst) = match direction {
        MetricDirection::Minimize => (best, worst),
        MetricDirection::Maximize => (worst, best),
    };
    let best_tier = values.values().filter(|value| *value == best).count();
    if best_tier == 1 {
        accumulator.audit.unique_top_tiers += 1;
    } else {
        accumulator.audit.tied_top_tiers += 1;
    }
    let alignment = accumulator
        .audit
        .oracle_support_alignment
        .as_mut()
        .expect("evaluator alignment enabled");
    if values.values().collect::<BTreeSet<_>>().len() == 1 {
        alignment.instances_with_no_metric_distinction += 1;
    }
    for (&edge, value) in &values {
        match support.get(&edge).copied() {
            Some(OracleEdgeSupportLabel::RequiredInEveryOptimum) => {
                alignment.required_observations += 1;
                alignment.required_in_top_tier += u64::from(value == best);
            }
            Some(OracleEdgeSupportLabel::AbsentFromEveryOptimum) => {
                alignment.excluded_observations += 1;
                alignment.excluded_in_bottom_tier += u64::from(value == worst);
            }
            _ => {}
        }
    }
    let entries = values.iter().collect::<Vec<_>>();
    for (left_index, (left_edge, left_value)) in entries.iter().enumerate() {
        for (right_edge, right_value) in entries.iter().skip(left_index + 1) {
            let Some(left_label) = support.get(left_edge).copied() else {
                continue;
            };
            let Some(right_label) = support.get(right_edge).copied() else {
                continue;
            };
            let left_support = support_rank(left_label);
            let right_support = support_rank(right_label);
            if left_support == right_support {
                continue;
            }
            alignment.support_pairs_compared += 1;
            let metric_order = match direction {
                MetricDirection::Minimize => left_value.cmp(right_value).reverse(),
                MetricDirection::Maximize => left_value.cmp(right_value),
            };
            let support_order = left_support.cmp(&right_support);
            alignment.correctly_ordered_support_pairs += u64::from(metric_order == support_order);
        }
    }
    Ok(())
}

const fn support_rank(label: OracleEdgeSupportLabel) -> u8 {
    match label {
        OracleEdgeSupportLabel::AbsentFromEveryOptimum => 0,
        OracleEdgeSupportLabel::PresentInSomeOptimum => 1,
        OracleEdgeSupportLabel::RequiredInEveryOptimum => 2,
    }
}

fn add_work(target: &mut WorkUnits, work: WorkUnits) -> Result<(), MetricKernelAuditError> {
    target.0 = target
        .0
        .checked_add(work.0)
        .ok_or(MetricKernelAuditError::Overflow)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_exact_kernel_emits_an_independent_evaluator_only_audit() {
        let specs = AtomicMetricKey::ALL.map(MetricAuditSpec::for_metric);
        let first = audit_discovery_metric_kernels(&TspCorpusConfig::ci_smoke(), &specs).unwrap();
        let second = audit_discovery_metric_kernels(&TspCorpusConfig::ci_smoke(), &specs).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.len(), AtomicMetricKey::ALL.len());
        assert!(first.iter().all(|audit| {
            audit.coverage > 0
                && audit.missing_observations == 0
                && audit.distinct_values > 0
                && audit.total_quote_work == audit.total_actual_work
                && audit.cache_hits > 0
                && audit.cache_misses > 0
                && audit.oracle_support_alignment.is_some()
        }));
        assert!(
            first
                .iter()
                .filter(|audit| {
                    AtomicMetricKey::SELECTED_MST
                        .iter()
                        .any(|metric| metric.definition().id == audit.metric)
                })
                .all(|audit| audit.representation_construction_work.0 > 0)
        );
    }
}
