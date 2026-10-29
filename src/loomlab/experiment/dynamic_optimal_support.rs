use crate::loomlab::atomic_metric::{
    CanonicalEdgeId, PartialTourState, TspExecutorInstance, admissible_actions, apply_transition,
};
use crate::loomlab::experiment::{
    ActionPreorderSummary, MetricTrajectory, MetricTrajectoryError, TrajectoryTermination,
};
use crate::loomlab::fingerprint::{SemanticStateFingerprint, StableExecutorInstanceFingerprint};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{ExactTspError, held_karp, matrix_distance};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DynamicOptimalSupport {
    RequiredAmongSurvivors,
    OptionalAmongSurvivors,
    AbsentFromSurvivors,
    NoGlobalOptimumRemaining,
}

impl DynamicOptimalSupport {
    pub const fn preserves_an_optimum(self) -> bool {
        matches!(
            self,
            Self::RequiredAmongSurvivors | Self::OptionalAmongSurvivors
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TopTierSupportProfile {
    pub required_actions: u32,
    pub optional_optimal_actions: u32,
    pub absent_actions: u32,
    pub total_actions: u32,
}

impl TopTierSupportProfile {
    pub const fn exposes_support_preserving_action(self) -> bool {
        self.required_actions > 0 || self.optional_optimal_actions > 0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NullBaselineDifferential {
    pub metric_only_preserves: u64,
    pub null_only_preserves: u64,
    pub both_preserve: u64,
    pub neither_preserves: u64,
    pub decisions_changed_from_null: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum DivergenceObservation {
    AtStep { step: u16 },
    NotObservedBeforeTermination,
    AlreadyDivergedAtTraceStart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DynamicActionSupport {
    pub action: CanonicalEdgeId,
    pub support: DynamicOptimalSupport,
    pub surviving_optima_if_selected: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DynamicDecisionSupportEntry {
    pub step: u16,
    pub semantic_state: SemanticStateFingerprint,
    pub surviving_optima_before: u64,
    pub actions: Box<[DynamicActionSupport]>,
    pub selected_action: CanonicalEdgeId,
    pub selected_support: DynamicOptimalSupport,
    pub surviving_optima_after_selected: u64,
    pub top_tier_support: TopTierSupportProfile,
    pub bottom_tier_support: TopTierSupportProfile,
    pub null_action: CanonicalEdgeId,
    pub null_support: DynamicOptimalSupport,
    pub surviving_optima_after_null: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OptimalSurvivalAudit {
    pub optimal_completion_possible_initially: bool,
    pub divergence: DivergenceObservation,
    /// Initial count followed by one count after every committed transition.
    pub optimal_tours_surviving_by_step: Box<[u64]>,
    pub support_preserving_decisions: u16,
    pub support_destroying_decisions: u16,
    pub final_tour_cost: Option<u64>,
    pub optimal_tour_cost: u64,
    /// Present only for completed trajectories.
    pub final_regret: Option<ExactRegret>,
    pub optimum_alive_at_termination: bool,
    pub prefix_decisions_observed: u16,
    pub null_differential: NullBaselineDifferential,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EvaluatedMetricTrajectory {
    pub trajectory: MetricTrajectory,
    pub decisions: Box<[DynamicDecisionSupportEntry]>,
    pub survival: OptimalSurvivalAudit,
    pub oracle_work: WorkUnits,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OracleEvaluationError {
    #[error("exact oracle supports only the bounded pilot instance sizes")]
    UnsupportedInstance,
    #[error("oracle arithmetic overflowed")]
    Overflow,
    #[error("oracle received a state or action for a different instance")]
    InstanceMismatch,
    #[error("optimal-tour reconstruction produced no optimum")]
    EmptyOptimalFamily,
    #[error("trajectory replay disagreed with the executor trace")]
    TraceMismatch,
}

pub trait OptimalCompletionEvaluator {
    fn global_optimum_cost(
        &self,
        instance: &TspExecutorInstance,
    ) -> Result<u64, OracleEvaluationError>;

    fn classify_action(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: CanonicalEdgeId,
    ) -> Result<DynamicOptimalSupport, OracleEvaluationError>;

    fn count_surviving_optima(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
    ) -> Result<Option<u64>, OracleEvaluationError>;

    fn count_surviving_if_selected(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: CanonicalEdgeId,
    ) -> Result<u64, OracleEvaluationError>;

    fn construction_work(&self) -> WorkUnits;
}

/// Exact bounded implementation. Enumeration is hidden behind the evaluator
/// interface; future implementations may use constrained DP or compressed
/// optimal-tour families without changing replay semantics.
#[derive(Clone, Debug)]
pub struct EnumeratedOptimalCompletionEvaluator {
    instance: StableExecutorInstanceFingerprint,
    city_count: usize,
    optimum_cost: u64,
    optimal_tour_edge_masks: Box<[u64]>,
    construction_work: WorkUnits,
}

impl EnumeratedOptimalCompletionEvaluator {
    pub fn build(instance: &TspExecutorInstance) -> Result<Self, OracleEvaluationError> {
        let n = instance.city_count();
        if !(3..=10).contains(&n) || instance.canonical_edges.len() > 64 {
            return Err(OracleEvaluationError::UnsupportedInstance);
        }
        let exact = held_karp(&instance.matrix).map_err(map_exact_error)?;
        let state_count = 1_usize << (n - 1);
        let mut costs = vec![vec![u64::MAX; n]; state_count];
        let mut work = exact.work;
        for city in 1..n {
            costs[1 << (city - 1)][city] = matrix_distance(&instance.matrix, 0, city);
        }
        for mask in 1..state_count {
            for last in 1..n {
                let last_bit = 1 << (last - 1);
                if mask & last_bit == 0 || mask == last_bit {
                    continue;
                }
                let previous_mask = mask ^ last_bit;
                for previous in 1..n {
                    if previous_mask & (1 << (previous - 1)) == 0
                        || costs[previous_mask][previous] == u64::MAX
                    {
                        continue;
                    }
                    work = work.checked_add(1).ok_or(OracleEvaluationError::Overflow)?;
                    let candidate = costs[previous_mask][previous]
                        .checked_add(matrix_distance(&instance.matrix, previous, last))
                        .ok_or(OracleEvaluationError::Overflow)?;
                    costs[mask][last] = costs[mask][last].min(candidate);
                }
            }
        }
        let full = state_count - 1;
        let mut tours = BTreeSet::new();
        for last in 1..n {
            let closed = costs[full][last]
                .checked_add(matrix_distance(&instance.matrix, last, 0))
                .ok_or(OracleEvaluationError::Overflow)?;
            if closed == exact.cost {
                let closing = edge_bit(n, last, 0)?;
                enumerate_optimal_paths(
                    &instance.matrix,
                    &costs,
                    full,
                    last,
                    closing,
                    &mut tours,
                    &mut work,
                )?;
            }
        }
        if tours.is_empty() {
            return Err(OracleEvaluationError::EmptyOptimalFamily);
        }
        Ok(Self {
            instance: instance.stable_fingerprint,
            city_count: n,
            optimum_cost: exact.cost,
            optimal_tour_edge_masks: tours.into_iter().collect::<Vec<_>>().into_boxed_slice(),
            construction_work: WorkUnits(work),
        })
    }

    pub fn optimal_tour_count(&self) -> usize {
        self.optimal_tour_edge_masks.len()
    }

    fn require_instance(
        &self,
        instance: &TspExecutorInstance,
    ) -> Result<(), OracleEvaluationError> {
        if instance.stable_fingerprint != self.instance || instance.city_count() != self.city_count
        {
            return Err(OracleEvaluationError::InstanceMismatch);
        }
        Ok(())
    }

    fn state_mask(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
    ) -> Result<u64, OracleEvaluationError> {
        self.require_instance(instance)?;
        if state.instance != instance.stable_fingerprint {
            return Err(OracleEvaluationError::InstanceMismatch);
        }
        state.selected_edges.0.iter().try_fold(0_u64, |mask, edge| {
            Ok(mask
                | edge_bit(
                    self.city_count,
                    usize::from(edge.left),
                    usize::from(edge.right),
                )?)
        })
    }

    fn counts_for_state(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: Option<CanonicalEdgeId>,
    ) -> Result<(u64, u64), OracleEvaluationError> {
        let required = self.state_mask(instance, state)?;
        let action_bit = action
            .map(|edge| {
                edge_bit(
                    self.city_count,
                    usize::from(edge.left),
                    usize::from(edge.right),
                )
            })
            .transpose()?;
        let mut survivors = 0_u64;
        let mut with_action = 0_u64;
        for &tour in &self.optimal_tour_edge_masks {
            if tour & required != required {
                continue;
            }
            survivors += 1;
            if action_bit.is_none_or(|bit| tour & bit != 0) {
                with_action += 1;
            }
        }
        Ok((survivors, with_action))
    }

    pub fn surviving_if_selected(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: CanonicalEdgeId,
    ) -> Result<u64, OracleEvaluationError> {
        self.counts_for_state(instance, state, Some(action))
            .map(|(_, with_action)| with_action)
    }
}

impl OptimalCompletionEvaluator for EnumeratedOptimalCompletionEvaluator {
    fn global_optimum_cost(
        &self,
        instance: &TspExecutorInstance,
    ) -> Result<u64, OracleEvaluationError> {
        self.require_instance(instance)?;
        Ok(self.optimum_cost)
    }

    fn classify_action(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: CanonicalEdgeId,
    ) -> Result<DynamicOptimalSupport, OracleEvaluationError> {
        let (survivors, with_action) = self.counts_for_state(instance, state, Some(action))?;
        Ok(if survivors == 0 {
            DynamicOptimalSupport::NoGlobalOptimumRemaining
        } else if with_action == 0 {
            DynamicOptimalSupport::AbsentFromSurvivors
        } else if with_action == survivors {
            DynamicOptimalSupport::RequiredAmongSurvivors
        } else {
            DynamicOptimalSupport::OptionalAmongSurvivors
        })
    }

    fn count_surviving_optima(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
    ) -> Result<Option<u64>, OracleEvaluationError> {
        self.counts_for_state(instance, state, None)
            .map(|(survivors, _)| Some(survivors))
    }

    fn count_surviving_if_selected(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        action: CanonicalEdgeId,
    ) -> Result<u64, OracleEvaluationError> {
        self.surviving_if_selected(instance, state, action)
    }

    fn construction_work(&self) -> WorkUnits {
        self.construction_work
    }
}

fn enumerate_optimal_paths(
    matrix: &crate::loomlab::representation::SymmetricDistanceMatrix,
    costs: &[Vec<u64>],
    mask: usize,
    last: usize,
    accumulated_edges: u64,
    tours: &mut BTreeSet<u64>,
    work: &mut u64,
) -> Result<(), OracleEvaluationError> {
    let n = usize::from(matrix.city_count);
    let last_bit = 1 << (last - 1);
    if mask == last_bit {
        if costs[mask][last] == matrix_distance(matrix, 0, last) {
            tours.insert(accumulated_edges | edge_bit(n, 0, last)?);
        }
        return Ok(());
    }
    let previous_mask = mask ^ last_bit;
    for previous in 1..n {
        if previous_mask & (1 << (previous - 1)) == 0 || costs[previous_mask][previous] == u64::MAX
        {
            continue;
        }
        *work = work.checked_add(1).ok_or(OracleEvaluationError::Overflow)?;
        let candidate = costs[previous_mask][previous]
            .checked_add(matrix_distance(matrix, previous, last))
            .ok_or(OracleEvaluationError::Overflow)?;
        if candidate == costs[mask][last] {
            enumerate_optimal_paths(
                matrix,
                costs,
                previous_mask,
                previous,
                accumulated_edges | edge_bit(n, previous, last)?,
                tours,
                work,
            )?;
        }
    }
    Ok(())
}

fn edge_bit(n: usize, left: usize, right: usize) -> Result<u64, OracleEvaluationError> {
    let (left, right) = if left < right {
        (left, right)
    } else {
        (right, left)
    };
    if left == right || right >= n {
        return Err(OracleEvaluationError::InstanceMismatch);
    }
    let before = left * (2 * n - left - 1) / 2;
    let index = before + (right - left - 1);
    (index < 64)
        .then(|| 1_u64 << index)
        .ok_or(OracleEvaluationError::UnsupportedInstance)
}

fn map_exact_error(error: ExactTspError) -> OracleEvaluationError {
    match error {
        ExactTspError::UnsupportedSize(_) => OracleEvaluationError::UnsupportedInstance,
        _ => OracleEvaluationError::Overflow,
    }
}

/// Implements `impl:LAB-ATOMIC-DYNAMIC-OPTIMAL-SUPPORT` and
/// `impl:LAB-ATOMIC-STATE-MATCHED-NULL`.
pub fn audit_metric_trajectory(
    instance: &TspExecutorInstance,
    trajectory: MetricTrajectory,
    evaluator: &impl OptimalCompletionEvaluator,
) -> Result<EvaluatedMetricTrajectory, OracleEvaluationError> {
    let optimum = evaluator.global_optimum_cost(instance)?;
    let mut state = PartialTourState::initial(instance);
    if state.semantic_fingerprint != trajectory.trace.initial_semantic_state {
        return Err(OracleEvaluationError::TraceMismatch);
    }
    let initial_survivors = evaluator
        .count_surviving_optima(instance, &state)?
        .ok_or(OracleEvaluationError::EmptyOptimalFamily)?;
    let mut survivor_counts = vec![initial_survivors];
    let mut decisions = Vec::with_capacity(trajectory.trace.entries.len());
    let mut first_divergence = None;
    let mut preserving = 0_u16;
    let mut destroying = 0_u16;
    let mut null_differential = NullBaselineDifferential::default();

    for entry in trajectory.trace.entries.iter() {
        if entry.semantic_state_fingerprint != state.semantic_fingerprint {
            return Err(OracleEvaluationError::TraceMismatch);
        }
        let action_set = admissible_actions(instance, &state)
            .map_err(|_| OracleEvaluationError::TraceMismatch)?;
        let action_ids = action_set
            .actions
            .iter()
            .map(|action| action.edge)
            .collect::<Vec<_>>();
        if action_ids.as_slice() != entry.admissible_actions.as_ref() {
            return Err(OracleEvaluationError::TraceMismatch);
        }
        let survivors_before = evaluator
            .count_surviving_optima(instance, &state)?
            .ok_or(OracleEvaluationError::EmptyOptimalFamily)?;
        let mut action_support = Vec::with_capacity(action_set.actions.len());
        for action in action_set.actions.iter() {
            action_support.push(DynamicActionSupport {
                action: action.edge,
                support: evaluator.classify_action(instance, &state, action.edge)?,
                surviving_optima_if_selected: evaluator.count_surviving_if_selected(
                    instance,
                    &state,
                    action.edge,
                )?,
            });
        }
        let selected = action_support
            .iter()
            .find(|support| support.action == entry.selected_action)
            .copied()
            .ok_or(OracleEvaluationError::TraceMismatch)?;
        let null_action = *entry
            .admissible_actions
            .iter()
            .min()
            .ok_or(OracleEvaluationError::TraceMismatch)?;
        let null = action_support
            .iter()
            .find(|support| support.action == null_action)
            .copied()
            .ok_or(OracleEvaluationError::TraceMismatch)?;
        let top_tier_support = support_profile(&entry.action_preorder, 0, &action_support)?;
        let bottom_index = entry
            .action_preorder
            .tiers
            .len()
            .checked_sub(1)
            .ok_or(OracleEvaluationError::TraceMismatch)?;
        let bottom_tier_support =
            support_profile(&entry.action_preorder, bottom_index, &action_support)?;
        if survivors_before > 0 {
            match (
                selected.support.preserves_an_optimum(),
                null.support.preserves_an_optimum(),
            ) {
                (true, false) => null_differential.metric_only_preserves += 1,
                (false, true) => null_differential.null_only_preserves += 1,
                (true, true) => null_differential.both_preserve += 1,
                (false, false) => null_differential.neither_preserves += 1,
            }
            null_differential.decisions_changed_from_null +=
                u64::from(entry.selected_action != null_action);
            if selected.support.preserves_an_optimum() {
                preserving = preserving.saturating_add(1);
            } else {
                destroying = destroying.saturating_add(1);
                first_divergence.get_or_insert(entry.step);
            }
        }
        let selected_action = action_set
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(OracleEvaluationError::TraceMismatch)?;
        let (next_state, delta) = apply_transition(instance, state, selected_action)
            .map_err(|_| OracleEvaluationError::TraceMismatch)?;
        if delta != entry.transition {
            return Err(OracleEvaluationError::TraceMismatch);
        }
        let after = evaluator
            .count_surviving_optima(instance, &next_state)?
            .ok_or(OracleEvaluationError::EmptyOptimalFamily)?;
        if after != selected.surviving_optima_if_selected {
            return Err(OracleEvaluationError::TraceMismatch);
        }
        survivor_counts.push(after);
        decisions.push(DynamicDecisionSupportEntry {
            step: entry.step,
            semantic_state: entry.semantic_state_fingerprint,
            surviving_optima_before: survivors_before,
            actions: action_support.into_boxed_slice(),
            selected_action: entry.selected_action,
            selected_support: selected.support,
            surviving_optima_after_selected: after,
            top_tier_support,
            bottom_tier_support,
            null_action,
            null_support: null.support,
            surviving_optima_after_null: null.surviving_optima_if_selected,
        });
        state = next_state;
    }
    if state.semantic_fingerprint != trajectory.trace.final_semantic_state {
        return Err(OracleEvaluationError::TraceMismatch);
    }
    let divergence = if initial_survivors == 0 {
        DivergenceObservation::AlreadyDivergedAtTraceStart
    } else if let Some(step) = first_divergence {
        DivergenceObservation::AtStep { step }
    } else {
        DivergenceObservation::NotObservedBeforeTermination
    };
    // Replay establishes the state; completion and cost must follow from it,
    // rather than from the caller's termination tag or reported cost.
    let complete = state.selected_edges.0.len() == instance.city_count()
        && state.degrees.0.iter().all(|degree| *degree == 2)
        && state.components.0.first().is_some_and(|first| {
            state
                .components
                .0
                .iter()
                .all(|component| component == first)
        });
    let final_regret = match (&trajectory.termination, trajectory.final_tour_cost) {
        (TrajectoryTermination::Completed, Some(reported_cost)) if complete => {
            let actual_cost = state
                .selected_edges
                .0
                .iter()
                .try_fold(0_u64, |cost, edge| {
                    let weight = instance
                        .edge_cost(*edge)
                        .ok_or(OracleEvaluationError::TraceMismatch)?;
                    cost.checked_add(weight)
                        .ok_or(OracleEvaluationError::Overflow)
                })?;
            if reported_cost != actual_cost || state.accumulated_cost != actual_cost {
                return Err(OracleEvaluationError::TraceMismatch);
            }
            Some(
                ExactRegret::new(actual_cost, optimum)
                    .ok_or(OracleEvaluationError::TraceMismatch)?,
            )
        }
        (TrajectoryTermination::Completed, _) => return Err(OracleEvaluationError::TraceMismatch),
        (_, None) if !complete => None,
        _ => return Err(OracleEvaluationError::TraceMismatch),
    };
    let optimum_alive_at_termination = survivor_counts.last().copied().unwrap_or(0) > 0;
    let survival = OptimalSurvivalAudit {
        optimal_completion_possible_initially: initial_survivors > 0,
        divergence,
        optimal_tours_surviving_by_step: survivor_counts.into_boxed_slice(),
        support_preserving_decisions: preserving,
        support_destroying_decisions: destroying,
        final_tour_cost: trajectory.final_tour_cost,
        optimal_tour_cost: optimum,
        final_regret,
        optimum_alive_at_termination,
        prefix_decisions_observed: u16::try_from(trajectory.trace.entries.len())
            .unwrap_or(u16::MAX),
        null_differential,
    };
    Ok(EvaluatedMetricTrajectory {
        trajectory,
        decisions: decisions.into_boxed_slice(),
        survival,
        oracle_work: evaluator.construction_work(),
    })
}

fn support_profile(
    preorder: &ActionPreorderSummary,
    tier_index: usize,
    actions: &[DynamicActionSupport],
) -> Result<TopTierSupportProfile, OracleEvaluationError> {
    let tier = preorder
        .tiers
        .get(tier_index)
        .ok_or(OracleEvaluationError::TraceMismatch)?;
    let mut profile = TopTierSupportProfile::default();
    for edge in tier.iter() {
        let support = actions
            .iter()
            .find(|support| support.action == *edge)
            .ok_or(OracleEvaluationError::TraceMismatch)?
            .support;
        profile.total_actions += 1;
        match support {
            DynamicOptimalSupport::RequiredAmongSurvivors => profile.required_actions += 1,
            DynamicOptimalSupport::OptionalAmongSurvivors => profile.optional_optimal_actions += 1,
            DynamicOptimalSupport::AbsentFromSurvivors
            | DynamicOptimalSupport::NoGlobalOptimumRemaining => profile.absent_actions += 1,
        }
    }
    Ok(profile)
}

impl From<MetricTrajectoryError> for OracleEvaluationError {
    fn from(_: MetricTrajectoryError) -> Self {
        Self::TraceMismatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{AtomicMetricKey, ExecutorBudget};
    use crate::loomlab::experiment::{
        MetricIntervention, MetricInterventionDirection, SingleMetricIntervention,
        run_metric_intervention,
    };
    use crate::loomlab::fingerprint::{StableArtifactHash, StableProblemHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;
    use crate::loomlab::tsp::TspInstanceFamily;

    fn instance() -> TspExecutorInstance {
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([1, 8, 1, 1, 8, 1]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "dynamic-support")),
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
    fn exact_dynamic_evaluator_matches_required_optional_and_absent_semantics() {
        let instance = instance();
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance).unwrap();
        let initial = PartialTourState::initial(&instance);
        assert_eq!(evaluator.optimal_tour_count(), 1);
        assert_eq!(
            evaluator
                .classify_action(&instance, &initial, CanonicalEdgeId::new(0, 1).unwrap())
                .unwrap(),
            DynamicOptimalSupport::RequiredAmongSurvivors
        );
        assert_eq!(
            evaluator
                .classify_action(&instance, &initial, CanonicalEdgeId::new(0, 2).unwrap())
                .unwrap(),
            DynamicOptimalSupport::AbsentFromSurvivors
        );
    }

    #[test]
    fn replay_records_first_irreversible_divergence_and_state_matched_null() {
        let instance = instance();
        let intervention = MetricIntervention::Single(
            SingleMetricIntervention::new(
                AtomicMetricKey::CandidateEdgeWeight,
                MetricInterventionDirection::Maximize,
            )
            .unwrap(),
        );
        let trajectory = run_metric_intervention(
            StableProblemHash(semantic_identity("test.problem", "support")),
            TspInstanceFamily::GeneralFiniteMetric,
            0,
            &instance,
            intervention,
            true,
            budget(),
        )
        .unwrap();
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance).unwrap();
        let audit = audit_metric_trajectory(&instance, trajectory, &evaluator).unwrap();
        assert!(matches!(
            audit.survival.divergence,
            DivergenceObservation::AtStep { .. }
        ));
        assert!(audit.survival.support_destroying_decisions > 0);
        assert_eq!(
            audit.survival.optimal_tours_surviving_by_step.len(),
            audit.trajectory.trace.entries.len() + 1
        );
    }

    #[test]
    fn budget_exhaustion_is_right_censored_not_semantic_divergence() {
        let instance = instance();
        let intervention = MetricIntervention::Single(
            SingleMetricIntervention::new(
                AtomicMetricKey::CandidateEdgeWeight,
                MetricInterventionDirection::Minimize,
            )
            .unwrap(),
        );
        let trajectory = run_metric_intervention(
            StableProblemHash(semantic_identity("test.problem", "censored")),
            TspInstanceFamily::GeneralFiniteMetric,
            0,
            &instance,
            intervention,
            true,
            ExecutorBudget {
                max_metric_work: WorkUnits(0),
                ..budget()
            },
        )
        .unwrap();
        assert!(matches!(
            trajectory.termination,
            TrajectoryTermination::BudgetExhausted { .. }
        ));
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance).unwrap();
        let audit = audit_metric_trajectory(&instance, trajectory, &evaluator).unwrap();
        assert_eq!(
            audit.survival.divergence,
            DivergenceObservation::NotObservedBeforeTermination
        );
        assert!(audit.survival.final_regret.is_none());
        assert!(audit.survival.optimum_alive_at_termination);
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;
    use crate::loomlab::atomic_metric::ExecutorBudget;
    use crate::loomlab::experiment::{MetricIntervention, run_metric_intervention};
    use crate::loomlab::fingerprint::{StableArtifactHash, StableProblemHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;
    use crate::loomlab::tsp::TspInstanceFamily;

    #[test]
    fn trajectory_audit_rejects_empty_completed_trace() {
        let instance = TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 3,
            upper_triangle: Box::new([1; 3]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "l0033-f07")),
        })
        .unwrap();
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance).unwrap();
        let budget = ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 1_000_000,
            max_metric_work: WorkUnits(100_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        };
        let run = |budget| {
            run_metric_intervention(
                StableProblemHash(semantic_identity("test.problem", "l0033-f07")),
                TspInstanceFamily::GeneralFiniteMetric,
                0,
                &instance,
                MetricIntervention::all_tied(),
                true,
                budget,
            )
            .unwrap()
        };
        let completed = run(budget.clone());
        assert!(matches!(
            completed.termination,
            TrajectoryTermination::Completed
        ));
        assert_eq!(completed.final_tour_cost, Some(3));
        let mut forged = completed.clone();
        forged.trace.entries = Box::new([]);
        forged.trace.final_semantic_state = forged.trace.initial_semantic_state;
        assert_eq!(
            audit_metric_trajectory(&instance, forged, &evaluator),
            Err(OracleEvaluationError::TraceMismatch)
        );

        let accepted = audit_metric_trajectory(&instance, completed.clone(), &evaluator).unwrap();
        assert_eq!(accepted.survival.final_regret.unwrap().excess_cost, 0);
        for cost in [None, Some(4)] {
            let mut wrong_cost = completed.clone();
            wrong_cost.final_tour_cost = cost;
            assert_eq!(
                audit_metric_trajectory(&instance, wrong_cost, &evaluator),
                Err(OracleEvaluationError::TraceMismatch)
            );
        }
        for cost in [None, Some(3)] {
            let mut wrong_tag = completed.clone();
            wrong_tag.termination = TrajectoryTermination::DeadEnd;
            wrong_tag.final_tour_cost = cost;
            assert_eq!(
                audit_metric_trajectory(&instance, wrong_tag, &evaluator),
                Err(OracleEvaluationError::TraceMismatch)
            );
        }
        let censored = run(ExecutorBudget {
            max_states_expanded: 0,
            ..budget
        });
        assert!(matches!(
            censored.termination,
            TrajectoryTermination::BudgetExhausted { .. }
        ));
        assert!(
            audit_metric_trajectory(&instance, censored.clone(), &evaluator)
                .unwrap()
                .survival
                .final_regret
                .is_none()
        );
        let mut false_cost = censored;
        false_cost.final_tour_cost = Some(3);
        assert_eq!(
            audit_metric_trajectory(&instance, false_cost, &evaluator),
            Err(OracleEvaluationError::TraceMismatch)
        );
    }
}
