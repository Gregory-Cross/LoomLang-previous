use crate::loomlab::atomic_metric::{
    ActionPreorder, AdmissibleActionRanker, AdmissibleEdge, AtomicMetricKey,
    AvailableRepresentationBundle, BudgetExhaustion, DecisionContext, DecisionTrace,
    DecisionWorkQuote, DecisionWorkReservation, DeterministicSelectedMinimumSpanningTree,
    EdgePruningMode, ExactMetricValue, ExecutionWork, ExecutorBudget, ExecutorConfig,
    ExecutorInvariantError, ExecutorOutcome, MetricAcquisitionEngine, MetricDefinitionId,
    MetricObservationBundle, MetricObservationCache, MetricRequest, PartialTourState, RankError,
    SearchMode, StateDelta, TspExecutorInstance, execute_single_trajectory, replay_decision_trace,
};
use crate::loomlab::fingerprint::{
    ExecutionSnapshotFingerprint, MetricInterventionId, MetricObservationBundleFingerprint,
    SemanticStateFingerprint, StableDecisionTraceFingerprint, StableProblemHash, semantic_identity,
    writer,
};
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::tsp::{
    CorpusPartition, TspCorpusConfig, TspInstanceFamily, load_for_induction,
};
use serde::Serialize;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricInterventionDirection {
    Minimize,
    Maximize,
    PreferTrue,
    PreferFalse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct SingleMetricIntervention {
    pub id: MetricInterventionId,
    pub key: AtomicMetricKey,
    pub metric: MetricDefinitionId,
    pub direction: MetricInterventionDirection,
}

impl SingleMetricIntervention {
    pub fn new(
        key: AtomicMetricKey,
        direction: MetricInterventionDirection,
    ) -> Result<Self, MetricTrajectoryError> {
        let boolean = matches!(
            key,
            AtomicMetricKey::FinalCycleClosure | AtomicMetricKey::CandidateIsSelectedMstEdge
        );
        let valid = matches!(
            (boolean, direction),
            (
                true,
                MetricInterventionDirection::PreferTrue | MetricInterventionDirection::PreferFalse
            ) | (
                false,
                MetricInterventionDirection::Minimize | MetricInterventionDirection::Maximize
            )
        );
        if !valid {
            return Err(MetricTrajectoryError::InvalidDirection);
        }
        let mut hash = writer("loom.lab.atomic.single-metric-intervention-v1");
        hash.write_str(key.name());
        hash.write_u8(match direction {
            MetricInterventionDirection::Minimize => 0,
            MetricInterventionDirection::Maximize => 1,
            MetricInterventionDirection::PreferTrue => 2,
            MetricInterventionDirection::PreferFalse => 3,
        });
        Ok(Self {
            id: MetricInterventionId(hash.finish()),
            key,
            metric: key.definition().id,
            direction,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum MetricIntervention {
    AllTied { id: MetricInterventionId },
    Single(SingleMetricIntervention),
}

impl MetricIntervention {
    pub fn all_tied() -> Self {
        Self::AllTied {
            id: MetricInterventionId(semantic_identity(
                "loom.lab.atomic.metric-intervention",
                "all-tied-null-v1",
            )),
        }
    }

    pub const fn id(self) -> MetricInterventionId {
        match self {
            Self::AllTied { id } => id,
            Self::Single(intervention) => intervention.id,
        }
    }
}

pub fn all_metric_interventions() -> Result<Box<[MetricIntervention]>, MetricTrajectoryError> {
    let mut interventions = vec![MetricIntervention::all_tied()];
    for key in AtomicMetricKey::B25_HISTORICAL {
        let directions: [MetricInterventionDirection; 2] = if matches!(
            key,
            AtomicMetricKey::FinalCycleClosure | AtomicMetricKey::CandidateIsSelectedMstEdge
        ) {
            [
                MetricInterventionDirection::PreferTrue,
                MetricInterventionDirection::PreferFalse,
            ]
        } else {
            [
                MetricInterventionDirection::Minimize,
                MetricInterventionDirection::Maximize,
            ]
        };
        for direction in directions {
            interventions.push(MetricIntervention::Single(SingleMetricIntervention::new(
                key, direction,
            )?));
        }
    }
    Ok(interventions.into_boxed_slice())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionPreorderSummary {
    /// First tier is best. Each tier is canonicalized independently.
    pub tiers: Box<[Box<[crate::loomlab::atomic_metric::CanonicalEdgeId]>]>,
}

impl ActionPreorderSummary {
    fn from_preorder(preorder: &ActionPreorder) -> Self {
        Self {
            tiers: preorder
                .tiers
                .iter()
                .map(|tier| {
                    let mut edges = tier.iter().map(|action| action.edge).collect::<Vec<_>>();
                    edges.sort_unstable();
                    edges.into_boxed_slice()
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }

    pub fn top_tier(&self) -> &[crate::loomlab::atomic_metric::CanonicalEdgeId] {
        self.tiers.first().map_or(&[], Box::as_ref)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricDecisionTraceEntry {
    pub step: u16,
    pub semantic_state_fingerprint: SemanticStateFingerprint,
    pub execution_snapshot_fingerprint: ExecutionSnapshotFingerprint,
    pub admissible_actions: Box<[crate::loomlab::atomic_metric::CanonicalEdgeId]>,
    pub observation_bundle_fingerprint: MetricObservationBundleFingerprint,
    pub action_preorder: ActionPreorderSummary,
    pub selected_action: crate::loomlab::atomic_metric::CanonicalEdgeId,
    pub top_tier_size: u16,
    pub canonical_tiebreak_used: bool,
    pub quoted_work: WorkUnits,
    pub actual_work: WorkUnits,
    pub cache_hits: u32,
    pub cache_misses: u32,
    pub transition: StateDelta,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricDecisionTrace {
    pub initial_semantic_state: SemanticStateFingerprint,
    pub entries: Box<[MetricDecisionTraceEntry]>,
    pub final_semantic_state: SemanticStateFingerprint,
    pub executor_trace_fingerprint: StableDecisionTraceFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum TrajectoryTermination {
    Completed,
    DeadEnd,
    BudgetExhausted {
        details: BudgetExhaustion,
    },
    InvariantViolation {
        diagnostic: ExecutorInvariantError,
    },
    EmergencyTimeout {
        elapsed_millis: u128,
        last_completed_step: usize,
        deterministic_work_consumed: WorkUnits,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricTrajectory {
    pub problem: StableProblemHash,
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub ordinal: u32,
    pub intervention: MetricIntervention,
    pub search_mode: SearchMode,
    pub edge_pruning_mode: EdgePruningMode,
    pub trace: MetricDecisionTrace,
    pub termination: TrajectoryTermination,
    pub final_tour_cost: Option<u64>,
    pub work: ExecutionWork,
    pub representation_work: WorkUnits,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MetricTrajectoryError {
    #[error("only the discovery corpus may be loaded for metric interventions")]
    Corpus,
    #[error("metric intervention uses a direction incompatible with its exact codomain")]
    InvalidDirection,
    #[error("selected MST representation construction failed")]
    SelectedMst,
    #[error("metric acquisition or ranking failed")]
    Metric,
    #[error("executor trace and metric record streams disagree")]
    TraceMismatch,
    #[error("metric trajectory work arithmetic overflowed")]
    WorkOverflow,
}

/// Executes every single-metric orientation plus the all-tied null over the
/// discovery partition only. No evaluator oracle is constructed here.
/// Implements `impl:LAB-ATOMIC-LIVE-METRIC-TRAJECTORY`.
pub fn run_discovery_metric_trajectories(
    config: &TspCorpusConfig,
    cache_enabled: bool,
    budget: ExecutorBudget,
) -> Result<Box<[MetricTrajectory]>, MetricTrajectoryError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| MetricTrajectoryError::Corpus)?;
    let interventions = all_metric_interventions()?;
    let mut trajectories = Vec::with_capacity(corpus.instances.len() * interventions.len());
    for corpus_instance in &corpus.instances {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| MetricTrajectoryError::TraceMismatch)?;
        for &intervention in interventions.iter() {
            trajectories.push(run_metric_intervention(
                corpus_instance.problem_hash,
                corpus_instance.family,
                u32::try_from(corpus_instance.ordinal)
                    .map_err(|_| MetricTrajectoryError::WorkOverflow)?,
                &instance,
                intervention,
                cache_enabled,
                budget,
            )?);
        }
    }
    Ok(trajectories.into_boxed_slice())
}

#[derive(Clone)]
struct DecisionMetricRecord {
    semantic_state: SemanticStateFingerprint,
    actions: Box<[crate::loomlab::atomic_metric::CanonicalEdgeId]>,
    bundle_fingerprint: MetricObservationBundleFingerprint,
    actual_work: WorkUnits,
    cache_hits: u32,
    cache_misses: u32,
}

struct MetricInterventionRanker {
    intervention: SingleMetricIntervention,
    engine: RefCell<MetricAcquisitionEngine>,
    records: RefCell<Vec<DecisionMetricRecord>>,
}

impl MetricInterventionRanker {
    fn new(intervention: SingleMetricIntervention, cache_enabled: bool) -> Self {
        Self {
            intervention,
            engine: RefCell::new(MetricAcquisitionEngine::new(if cache_enabled {
                MetricObservationCache::enabled()
            } else {
                MetricObservationCache::disabled()
            })),
            records: RefCell::new(Vec::new()),
        }
    }

    fn take_records(&self) -> Vec<DecisionMetricRecord> {
        std::mem::take(&mut *self.records.borrow_mut())
    }
}

impl AdmissibleActionRanker for MetricInterventionRanker {
    fn quote(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        self.engine
            .borrow()
            .quote(
                context,
                actions,
                &MetricRequest::single(self.intervention.key),
            )
            .map_err(|_| RankError::Unavailable)
    }

    fn rank(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        let request = MetricRequest::single(self.intervention.key);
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
            .map_err(|_| RankError::Unavailable)?;
        let preorder = rank_exact_bundle(
            actions,
            transaction.bundle(),
            self.intervention.metric,
            self.intervention.direction,
        )
        .map_err(|_| RankError::Unavailable)?;
        let bundle = self.engine.borrow_mut().commit(transaction);
        self.records.borrow_mut().push(DecisionMetricRecord {
            semantic_state: context.state.semantic_fingerprint,
            actions: canonical_action_ids(actions),
            bundle_fingerprint: MetricObservationBundleFingerprint(bundle.stable_fingerprint),
            actual_work: bundle.work.actual,
            cache_hits: u32::from(bundle.work.cache_hit),
            cache_misses: u32::from(!bundle.work.cache_hit),
        });
        Ok(preorder)
    }
}

struct AllTiedAuditRanker {
    records: RefCell<Vec<DecisionMetricRecord>>,
}

impl AllTiedAuditRanker {
    fn new() -> Self {
        Self {
            records: RefCell::new(Vec::new()),
        }
    }

    fn take_records(&self) -> Vec<DecisionMetricRecord> {
        std::mem::take(&mut *self.records.borrow_mut())
    }
}

impl AdmissibleActionRanker for AllTiedAuditRanker {
    fn quote(
        &self,
        _context: &DecisionContext<'_>,
        _actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        Ok(DecisionWorkQuote::default())
    }

    fn rank(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        _reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        self.records.borrow_mut().push(DecisionMetricRecord {
            semantic_state: context.state.semantic_fingerprint,
            actions: canonical_action_ids(actions),
            bundle_fingerprint: MetricObservationBundleFingerprint(semantic_identity(
                "loom.lab.atomic.metric-observation-bundle",
                "all-tied-null",
            )),
            actual_work: WorkUnits(0),
            cache_hits: 0,
            cache_misses: 0,
        });
        Ok(ActionPreorder {
            tiers: vec![actions.to_vec()],
        })
    }
}

fn canonical_action_ids(
    actions: &[AdmissibleEdge],
) -> Box<[crate::loomlab::atomic_metric::CanonicalEdgeId]> {
    let mut ids = actions.iter().map(|action| action.edge).collect::<Vec<_>>();
    ids.sort_unstable();
    ids.into_boxed_slice()
}

fn rank_exact_bundle(
    actions: &[AdmissibleEdge],
    bundle: &MetricObservationBundle,
    metric: MetricDefinitionId,
    direction: MetricInterventionDirection,
) -> Result<ActionPreorder, MetricTrajectoryError> {
    let mut ranked = actions
        .iter()
        .copied()
        .map(|action| {
            bundle
                .observation(metric, action.edge)
                .map(|observation| (observation.value.clone(), action))
                .ok_or(MetricTrajectoryError::Metric)
        })
        .collect::<Result<Vec<_>, _>>()?;
    ranked.sort_unstable_by(|(left_value, left_action), (right_value, right_action)| {
        let order = compare_values(left_value, right_value, direction);
        order.then_with(|| left_action.edge.cmp(&right_action.edge))
    });
    let mut tiers = Vec::<Vec<AdmissibleEdge>>::new();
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

fn compare_values(
    left: &ExactMetricValue,
    right: &ExactMetricValue,
    direction: MetricInterventionDirection,
) -> std::cmp::Ordering {
    match direction {
        MetricInterventionDirection::Minimize | MetricInterventionDirection::PreferFalse => {
            left.cmp(right)
        }
        MetricInterventionDirection::Maximize | MetricInterventionDirection::PreferTrue => {
            left.cmp(right).reverse()
        }
    }
}

pub fn run_metric_intervention(
    problem: StableProblemHash,
    family: TspInstanceFamily,
    ordinal: u32,
    instance: &TspExecutorInstance,
    intervention: MetricIntervention,
    cache_enabled: bool,
    budget: ExecutorBudget,
) -> Result<MetricTrajectory, MetricTrajectoryError> {
    let needs_mst = matches!(
        intervention,
        MetricIntervention::Single(single) if AtomicMetricKey::SELECTED_MST.contains(&single.key)
    );
    let (representations, representation_work) = if needs_mst {
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(instance)
            .map_err(|_| MetricTrajectoryError::SelectedMst)?;
        let work = selected.construction_work;
        (
            AvailableRepresentationBundle::default().with_selected_mst(selected),
            work,
        )
    } else {
        (AvailableRepresentationBundle::default(), WorkUnits(0))
    };
    let config = ExecutorConfig {
        mode: SearchMode::SingleTrajectory,
        budget,
    };
    let (outcome, records) = match intervention {
        MetricIntervention::AllTied { .. } => {
            let ranker = AllTiedAuditRanker::new();
            let outcome = execute_single_trajectory(instance, &representations, &ranker, config);
            (outcome, ranker.take_records())
        }
        MetricIntervention::Single(single) => {
            let ranker = MetricInterventionRanker::new(single, cache_enabled);
            let outcome = execute_single_trajectory(instance, &representations, &ranker, config);
            (outcome, ranker.take_records())
        }
    };
    finish_trajectory(
        problem,
        family,
        ordinal,
        instance,
        intervention,
        outcome,
        records,
        representation_work,
    )
}

fn finish_trajectory(
    problem: StableProblemHash,
    family: TspInstanceFamily,
    ordinal: u32,
    instance: &TspExecutorInstance,
    intervention: MetricIntervention,
    outcome: ExecutorOutcome,
    records: Vec<DecisionMetricRecord>,
    representation_work: WorkUnits,
) -> Result<MetricTrajectory, MetricTrajectoryError> {
    let (termination, final_tour_cost, executor_trace, work, final_state) = match outcome {
        ExecutorOutcome::Completed { tour, trace, work } => {
            let final_state = replay_decision_trace(instance, &trace)
                .map_err(|_| MetricTrajectoryError::TraceMismatch)?
                .final_state;
            (
                TrajectoryTermination::Completed,
                Some(tour.cost),
                trace,
                work,
                final_state,
            )
        }
        ExecutorOutcome::DeadEnd { state, trace, work } => {
            (TrajectoryTermination::DeadEnd, None, trace, work, state)
        }
        ExecutorOutcome::BudgetExhausted {
            details,
            trace,
            work,
        } => {
            let final_state = replay_decision_trace(instance, &trace)
                .map_err(|_| MetricTrajectoryError::TraceMismatch)?
                .final_state;
            (
                TrajectoryTermination::BudgetExhausted { details },
                None,
                trace,
                work,
                final_state,
            )
        }
        ExecutorOutcome::InvariantViolation { diagnostic } => (
            TrajectoryTermination::InvariantViolation { diagnostic },
            None,
            empty_trace(instance),
            ExecutionWork::default(),
            PartialTourState::initial(instance),
        ),
        ExecutorOutcome::EmergencyTimeout {
            elapsed_millis,
            last_completed_step,
            deterministic_work_consumed,
        } => (
            TrajectoryTermination::EmergencyTimeout {
                elapsed_millis,
                last_completed_step,
                deterministic_work_consumed,
            },
            None,
            empty_trace(instance),
            ExecutionWork::default(),
            PartialTourState::initial(instance),
        ),
    };
    let trace = metric_trace(
        instance,
        &executor_trace,
        records,
        final_state.semantic_fingerprint,
    )?;
    Ok(MetricTrajectory {
        problem,
        family,
        city_count: instance.matrix.city_count,
        ordinal,
        intervention,
        search_mode: SearchMode::SingleTrajectory,
        edge_pruning_mode: EdgePruningMode::None,
        trace,
        termination,
        final_tour_cost,
        work,
        representation_work,
    })
}

fn empty_trace(instance: &TspExecutorInstance) -> DecisionTrace {
    // Invariant/timeout outcomes intentionally publish no executor trace. Build
    // the same empty shape through a zero-budget atomic execution.
    let ranker = AllTiedAuditRanker::new();
    match execute_single_trajectory(
        instance,
        &AvailableRepresentationBundle::default(),
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget: ExecutorBudget {
                max_states_expanded: 0,
                ..ExecutorBudget::default()
            },
        },
    ) {
        ExecutorOutcome::BudgetExhausted { trace, .. } => trace,
        _ => unreachable!("zero-state budget produces one empty trace"),
    }
}

fn metric_trace(
    instance: &TspExecutorInstance,
    executor: &DecisionTrace,
    records: Vec<DecisionMetricRecord>,
    final_semantic_state: SemanticStateFingerprint,
) -> Result<MetricDecisionTrace, MetricTrajectoryError> {
    if executor.entries.len() != records.len() {
        return Err(MetricTrajectoryError::TraceMismatch);
    }
    let mut entries = Vec::with_capacity(records.len());
    let mut prefix = writer("loom.lab.atomic.metric-decision-trace-prefix-v1");
    let mut cumulative_work = WorkUnits(0);
    for (executor_entry, record) in executor.entries.iter().zip(records) {
        if record.semantic_state
            != semantic_state_for_trace_entry(instance, executor, executor_entry.state_fingerprint)?
            || record.actions.as_ref()
                != canonical_action_ids(
                    &executor_entry
                        .action_preorder
                        .tiers
                        .iter()
                        .flatten()
                        .copied()
                        .collect::<Vec<_>>(),
                )
                .as_ref()
            || record.actual_work != executor_entry.quote.metric_work
        {
            return Err(MetricTrajectoryError::TraceMismatch);
        }
        cumulative_work.0 = cumulative_work
            .0
            .checked_add(executor_entry.admissibility_work.deterministic_total().0)
            .and_then(|value| value.checked_add(record.actual_work.0))
            .and_then(|value| value.checked_add(executor_entry.delta.transition_work.0))
            .ok_or(MetricTrajectoryError::WorkOverflow)?;
        prefix.write_u32(u32::from(executor_entry.selected_action.left));
        prefix.write_u32(u32::from(executor_entry.selected_action.right));
        let prefix_fingerprint = prefix.clone().finish();
        let mut snapshot = writer("loom.lab.atomic.execution-snapshot-v1");
        record.semantic_state.0.write_canonical(&mut snapshot);
        snapshot.write_u64(cumulative_work.0);
        prefix_fingerprint.write_canonical(&mut snapshot);
        let summary = ActionPreorderSummary::from_preorder(&executor_entry.action_preorder);
        entries.push(MetricDecisionTraceEntry {
            step: executor_entry.delta.step,
            semantic_state_fingerprint: record.semantic_state,
            execution_snapshot_fingerprint: ExecutionSnapshotFingerprint(snapshot.finish()),
            admissible_actions: record.actions,
            observation_bundle_fingerprint: record.bundle_fingerprint,
            top_tier_size: u16::try_from(summary.top_tier().len()).unwrap_or(u16::MAX),
            canonical_tiebreak_used: summary.top_tier().len() > 1,
            action_preorder: summary,
            selected_action: executor_entry.selected_action,
            quoted_work: executor_entry.quote.metric_work,
            actual_work: record.actual_work,
            cache_hits: record.cache_hits,
            cache_misses: record.cache_misses,
            transition: executor_entry.delta,
        });
    }
    Ok(MetricDecisionTrace {
        initial_semantic_state: PartialTourState::initial(instance).semantic_fingerprint,
        entries: entries.into_boxed_slice(),
        final_semantic_state,
        executor_trace_fingerprint: executor.fingerprint,
    })
}

fn semantic_state_for_trace_entry(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    target: crate::loomlab::fingerprint::StableStateFingerprint,
) -> Result<SemanticStateFingerprint, MetricTrajectoryError> {
    let mut state = PartialTourState::initial(instance);
    if state.stable_fingerprint == target {
        return Ok(state.semantic_fingerprint);
    }
    for entry in &trace.entries {
        let action = entry
            .action_preorder
            .tiers
            .iter()
            .flatten()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(MetricTrajectoryError::TraceMismatch)?;
        state = crate::loomlab::atomic_metric::apply_transition(instance, state, action)
            .map_err(|_| MetricTrajectoryError::TraceMismatch)?
            .0;
        if state.stable_fingerprint == target {
            return Ok(state.semantic_fingerprint);
        }
    }
    Err(MetricTrajectoryError::TraceMismatch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;
    use crate::loomlab::tsp::TspInstanceFamily;

    fn instance() -> TspExecutorInstance {
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 5,
            upper_triangle: Box::new([1, 3, 4, 2, 2, 5, 4, 1, 3, 2]),
            content_hash: StableArtifactHash(semantic_identity(
                "test.matrix",
                "dynamic-metric-trajectory",
            )),
        })
        .unwrap()
    }

    fn budget() -> ExecutorBudget {
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 1_000_000,
            max_metric_work: WorkUnits(100_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }

    #[test]
    fn live_single_metric_trace_replays_with_exact_work_and_full_tiers() {
        let intervention = MetricIntervention::Single(
            SingleMetricIntervention::new(
                AtomicMetricKey::MergedComponentSizeAfter,
                MetricInterventionDirection::Minimize,
            )
            .unwrap(),
        );
        let trajectory = run_metric_intervention(
            StableProblemHash(semantic_identity("test.problem", "dynamic")),
            TspInstanceFamily::GeneralFiniteMetric,
            0,
            &instance(),
            intervention,
            true,
            budget(),
        )
        .unwrap();
        assert_eq!(trajectory.termination, TrajectoryTermination::Completed);
        assert_eq!(trajectory.trace.entries.len(), 5);
        assert!(trajectory.trace.entries.iter().all(|entry| {
            entry.quoted_work == entry.actual_work
                && !entry.admissible_actions.is_empty()
                && !entry.action_preorder.tiers.is_empty()
        }));
    }

    #[test]
    fn cache_mode_and_action_input_order_do_not_change_semantic_tiers() {
        let single = SingleMetricIntervention::new(
            AtomicMetricKey::CandidateEdgeWeightRank,
            MetricInterventionDirection::Minimize,
        )
        .unwrap();
        let run = |cache_enabled| {
            run_metric_intervention(
                StableProblemHash(semantic_identity("test.problem", "cache")),
                TspInstanceFamily::GeneralFiniteMetric,
                0,
                &instance(),
                MetricIntervention::Single(single),
                cache_enabled,
                budget(),
            )
            .unwrap()
        };
        let cached = run(true);
        let uncached = run(false);
        assert_eq!(cached.trace, uncached.trace);

        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let actions = crate::loomlab::atomic_metric::admissible_actions(&instance, &state)
            .unwrap()
            .actions;
        let representations = AvailableRepresentationBundle::default();
        let context = DecisionContext {
            instance: &instance,
            state: &state,
            representations: &representations,
        };
        let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
        let request = MetricRequest::single(single.key);
        let quote = engine.quote(&context, &actions, &request).unwrap();
        let bundle = engine.begin(&context, &actions, &request, quote).unwrap();
        let forward =
            rank_exact_bundle(&actions, bundle.bundle(), single.metric, single.direction).unwrap();
        let mut reversed = actions.to_vec();
        reversed.reverse();
        let reverse =
            rank_exact_bundle(&reversed, bundle.bundle(), single.metric, single.direction).unwrap();
        assert_eq!(
            ActionPreorderSummary::from_preorder(&forward),
            ActionPreorderSummary::from_preorder(&reverse)
        );
    }

    #[test]
    fn all_tied_reference_keeps_tiebreaking_in_the_executor() {
        let trajectory = run_metric_intervention(
            StableProblemHash(semantic_identity("test.problem", "all-tied")),
            TspInstanceFamily::GeneralFiniteMetric,
            0,
            &instance(),
            MetricIntervention::all_tied(),
            true,
            budget(),
        )
        .unwrap();
        assert!(
            trajectory
                .trace
                .entries
                .iter()
                .all(|entry| entry.canonical_tiebreak_used || entry.admissible_actions.len() == 1)
        );
    }

    #[test]
    fn discovery_runner_executes_every_orientation_without_oracle_context() {
        let trajectories =
            run_discovery_metric_trajectories(&TspCorpusConfig::ci_smoke(), true, budget())
                .unwrap();
        let expected_interventions = 1 + AtomicMetricKey::B25_HISTORICAL.len() * 2;
        assert_eq!(trajectories.len() % expected_interventions, 0);
        assert!(trajectories.iter().all(|trajectory| {
            trajectory.search_mode == SearchMode::SingleTrajectory
                && trajectory.edge_pruning_mode == EdgePruningMode::None
                && matches!(trajectory.termination, TrajectoryTermination::Completed)
        }));
    }
}
