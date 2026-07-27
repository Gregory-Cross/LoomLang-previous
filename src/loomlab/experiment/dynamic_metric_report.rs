use crate::loomlab::atomic_metric::{ExecutorBudget, TspExecutorInstance};
use crate::loomlab::experiment::{
    ActionPreorderSummary, DivergenceObservation, DynamicOptimalSupport,
    EnumeratedOptimalCompletionEvaluator, EvaluatedMetricTrajectory, MetricIntervention,
    MetricTrajectoryError, NullBaselineDifferential, OracleEvaluationError, TrajectoryTermination,
    all_metric_interventions, audit_metric_trajectory, run_metric_intervention,
};
use crate::loomlab::fingerprint::{
    DynamicMetricReportHash, MetricInterventionId, SemanticStateFingerprint, StableFingerprint,
    StableProblemHash, semantic_identity, writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{
    CorpusIdentity, CorpusPartition, TspCorpusConfig, TspInstanceFamily, load_for_induction,
};
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DynamicDiscriminationProfile {
    pub decisions_observed: u64,
    pub flat_decisions: u64,
    pub unique_top_tier_decisions: u64,
    pub tied_top_tier_decisions: u64,
    pub total_top_tier_members: u64,
    pub total_admissible_actions: u64,
    pub maximum_top_tier_size: u16,
    pub distinct_action_orderings: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DynamicSupportAlignment {
    pub required_in_top_tier: u64,
    pub required_actions_observed: u64,
    pub absent_in_bottom_tier: u64,
    pub absent_actions_observed: u64,
    pub correctly_ordered_support_pairs: u64,
    pub support_pairs_observed: u64,
    pub support_preserving_selected_actions: u64,
    pub support_destroying_selected_actions: u64,
    pub trajectories_never_diverged: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DynamicExactRegretAggregate {
    pub numerator_hex: String,
    pub denominator_hex: String,
    pub sample_count: usize,
}

impl DynamicExactRegretAggregate {
    pub fn validate_canonical(&self) -> Result<(), &'static str> {
        fn canonical_hex(value: &str) -> bool {
            !value.is_empty()
                && (value == "0" || !value.starts_with('0'))
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        }
        if !canonical_hex(&self.numerator_hex) || !canonical_hex(&self.denominator_hex) {
            return Err("non-canonical hexadecimal rational");
        }
        let numerator = BigUnsigned::from_hex(&self.numerator_hex);
        let denominator = BigUnsigned::from_hex(&self.denominator_hex);
        if denominator.is_zero() {
            return Err("zero denominator");
        }
        if self.sample_count == 0 {
            return if numerator.is_zero() && denominator == BigUnsigned::one() {
                Ok(())
            } else {
                Err("empty aggregate must be 0/1")
            };
        }
        if numerator.is_zero() {
            return if denominator == BigUnsigned::one() {
                Ok(())
            } else {
                Err("zero aggregate must be 0/1")
            };
        }
        if BigUnsigned::coprime(numerator, denominator) {
            Ok(())
        } else {
            Err("aggregate fraction is not reduced")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OutcomeResourceProfile {
    pub completed: u64,
    pub dead_ends: u64,
    pub budget_exhaustions: u64,
    pub invariant_failures: u64,
    pub emergency_timeouts: u64,
    pub summed_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub states_expanded: u64,
    pub admissible_actions_measured: u64,
    pub admissibility_work: WorkUnits,
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub transition_work: WorkUnits,
    pub tie_break_reliance_count: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub optimum_alive_at_budget_exhaustion: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct DynamicProfileCellKey {
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub decision_depth: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DynamicProfileCell {
    pub key: DynamicProfileCellKey,
    pub discrimination: DynamicDiscriminationProfile,
    pub support: DynamicSupportAlignment,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DepthConditionedSurvival {
    pub intervention: MetricInterventionId,
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub depth: u16,
    pub trajectories_at_risk: u64,
    pub optimum_alive: u64,
    pub budget_censored_before_depth: u64,
    pub diverged_before_depth: u64,
    pub other_termination_before_depth: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InterventionDynamicProfile {
    pub intervention: MetricIntervention,
    pub discrimination: DynamicDiscriminationProfile,
    pub support: DynamicSupportAlignment,
    pub outcome: OutcomeResourceProfile,
    pub null_differential: NullBaselineDifferential,
    pub first_divergence_histogram: Box<[(u16, u64)]>,
    pub cells: Box<[DynamicProfileCell]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RankingEquivalenceClass {
    pub members: Box<[MetricInterventionId]>,
    pub states_compared: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StateMatchedMetricComplementarity {
    pub left: MetricInterventionId,
    pub right: MetricInterventionId,
    pub states_shared: u64,
    pub left_only_exposes_support_preserving_top_tier: u64,
    pub right_only_exposes_support_preserving_top_tier: u64,
    pub both_expose_support_preserving_top_tier: u64,
    pub neither_exposes_support_preserving_top_tier: u64,
    pub left_only_counterfactual_rescue_over_null: u64,
    pub right_only_counterfactual_rescue_over_null: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ParetoPoint {
    pub intervention: MetricInterventionId,
    pub summed_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub tie_break_reliance_count: u64,
    pub dominated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum B3ReadinessDisposition {
    RepeatedComplementarity,
    InformativeLargelyRedundant,
    ExclusionSignalWithoutConstruction,
    NotReady,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B3ReadinessEvidence {
    pub disposition: B3ReadinessDisposition,
    pub repeated_complementary_pairs: u64,
    pub interventions_with_metric_only_rescues: u64,
    pub interventions_with_absent_bottom_alignment: u64,
    /// Descriptive review threshold only; it is not a policy parameter.
    pub repeated_state_threshold: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DynamicMetricAuditReport {
    pub schema_version: u32,
    pub corpus: CorpusIdentity,
    pub intervention_profiles: Box<[InterventionDynamicProfile]>,
    pub depth_conditioned_survival: Box<[DepthConditionedSurvival]>,
    pub ranking_equivalence_classes: Box<[RankingEquivalenceClass]>,
    pub complementarity: Box<[StateMatchedMetricComplementarity]>,
    pub pareto: Box<[ParetoPoint]>,
    pub readiness: B3ReadinessEvidence,
    pub semantic_hash: DynamicMetricReportHash,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DynamicMetricReportError {
    #[error("discovery corpus access failed")]
    Corpus,
    #[error("metric trajectory failed")]
    Trajectory,
    #[error("offline optimal-support evaluation failed")]
    Oracle,
    #[error("deterministic report arithmetic overflowed")]
    Overflow,
    #[error("deterministic report serialization failed")]
    Serialization,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StateKey {
    problem: StableProblemHash,
    state: SemanticStateFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StateObservation {
    preorder: ActionPreorderSummary,
    exposes_support: bool,
    counterfactual_rescue: bool,
}

#[derive(Default)]
struct MutableDiscrimination {
    profile: DynamicDiscriminationProfile,
    orderings: BTreeSet<StableFingerprint>,
}

impl MutableDiscrimination {
    fn observe(&mut self, evaluated: &EvaluatedMetricTrajectory, index: usize) {
        let trace = &evaluated.trajectory.trace.entries[index];
        self.profile.decisions_observed += 1;
        self.profile.total_top_tier_members += u64::from(trace.top_tier_size);
        self.profile.total_admissible_actions += trace.admissible_actions.len() as u64;
        self.profile.maximum_top_tier_size =
            self.profile.maximum_top_tier_size.max(trace.top_tier_size);
        if trace.action_preorder.tiers.len() == 1 {
            self.profile.flat_decisions += 1;
        }
        if trace.top_tier_size == 1 {
            self.profile.unique_top_tier_decisions += 1;
        } else {
            self.profile.tied_top_tier_decisions += 1;
        }
        self.orderings
            .insert(preorder_fingerprint(&trace.action_preorder));
    }

    fn finish(mut self) -> DynamicDiscriminationProfile {
        self.profile.distinct_action_orderings = self.orderings.len() as u64;
        self.profile
    }
}

#[derive(Default)]
struct MutableSupport(DynamicSupportAlignment);

impl MutableSupport {
    fn observe(&mut self, evaluated: &EvaluatedMetricTrajectory, index: usize) {
        let decision = &evaluated.decisions[index];
        if decision.surviving_optima_before == 0 {
            return;
        }
        let trace = &evaluated.trajectory.trace.entries[index];
        let top = trace
            .action_preorder
            .tiers
            .first()
            .expect("validated preorder");
        let bottom = trace
            .action_preorder
            .tiers
            .last()
            .expect("validated preorder");
        let mut positions = BTreeMap::new();
        for (tier, edges) in trace.action_preorder.tiers.iter().enumerate() {
            for edge in edges.iter() {
                positions.insert(*edge, tier);
            }
        }
        for action in decision.actions.iter() {
            match action.support {
                DynamicOptimalSupport::RequiredAmongSurvivors => {
                    self.0.required_actions_observed += 1;
                    self.0.required_in_top_tier += u64::from(top.contains(&action.action));
                }
                DynamicOptimalSupport::AbsentFromSurvivors => {
                    self.0.absent_actions_observed += 1;
                    self.0.absent_in_bottom_tier += u64::from(bottom.contains(&action.action));
                }
                _ => {}
            }
        }
        for left in decision.actions.iter() {
            for right in decision.actions.iter() {
                let left_class = support_class(left.support);
                let right_class = support_class(right.support);
                if left_class >= right_class {
                    continue;
                }
                self.0.support_pairs_observed += 1;
                self.0.correctly_ordered_support_pairs +=
                    u64::from(positions[&left.action] < positions[&right.action]);
            }
        }
        if decision.selected_support.preserves_an_optimum() {
            self.0.support_preserving_selected_actions += 1;
        } else {
            self.0.support_destroying_selected_actions += 1;
        }
    }
}

fn support_class(support: DynamicOptimalSupport) -> u8 {
    match support {
        DynamicOptimalSupport::RequiredAmongSurvivors => 0,
        DynamicOptimalSupport::OptionalAmongSurvivors => 1,
        DynamicOptimalSupport::AbsentFromSurvivors => 2,
        DynamicOptimalSupport::NoGlobalOptimumRemaining => 3,
    }
}

struct ProfileAccumulator {
    intervention: MetricIntervention,
    discrimination: MutableDiscrimination,
    support: MutableSupport,
    regrets: ExactAggregate,
    maximum_regret: Option<ExactRegret>,
    completed: u64,
    dead_ends: u64,
    budget_exhaustions: u64,
    invariant_failures: u64,
    emergency_timeouts: u64,
    states_expanded: u64,
    admissible_actions_measured: u64,
    admissibility_work: u64,
    representation_work: u64,
    metric_work: u64,
    transition_work: u64,
    tie_break_reliance_count: u64,
    cache_hits: u64,
    cache_misses: u64,
    optimum_alive_at_budget_exhaustion: u64,
    null: NullBaselineDifferential,
    divergence: BTreeMap<u16, u64>,
    cells: BTreeMap<DynamicProfileCellKey, (MutableDiscrimination, MutableSupport)>,
}

impl ProfileAccumulator {
    fn new(intervention: MetricIntervention) -> Self {
        Self {
            intervention,
            discrimination: MutableDiscrimination::default(),
            support: MutableSupport::default(),
            regrets: ExactAggregate::default(),
            maximum_regret: None,
            completed: 0,
            dead_ends: 0,
            budget_exhaustions: 0,
            invariant_failures: 0,
            emergency_timeouts: 0,
            states_expanded: 0,
            admissible_actions_measured: 0,
            admissibility_work: 0,
            representation_work: 0,
            metric_work: 0,
            transition_work: 0,
            tie_break_reliance_count: 0,
            cache_hits: 0,
            cache_misses: 0,
            optimum_alive_at_budget_exhaustion: 0,
            null: NullBaselineDifferential::default(),
            divergence: BTreeMap::new(),
            cells: BTreeMap::new(),
        }
    }

    fn observe(
        &mut self,
        evaluated: &EvaluatedMetricTrajectory,
    ) -> Result<(), DynamicMetricReportError> {
        for index in 0..evaluated.decisions.len() {
            self.discrimination.observe(evaluated, index);
            self.support.observe(evaluated, index);
            let entry = &evaluated.trajectory.trace.entries[index];
            let key = DynamicProfileCellKey {
                family: evaluated.trajectory.family,
                city_count: evaluated.trajectory.city_count,
                decision_depth: entry.step,
            };
            let cell = self.cells.entry(key).or_default();
            cell.0.observe(evaluated, index);
            cell.1.observe(evaluated, index);
            self.cache_hits = add(self.cache_hits, u64::from(entry.cache_hits))?;
            self.cache_misses = add(self.cache_misses, u64::from(entry.cache_misses))?;
        }
        match evaluated.trajectory.termination {
            TrajectoryTermination::Completed => self.completed += 1,
            TrajectoryTermination::DeadEnd => self.dead_ends += 1,
            TrajectoryTermination::BudgetExhausted { .. } => {
                self.budget_exhaustions += 1;
                self.optimum_alive_at_budget_exhaustion +=
                    u64::from(evaluated.survival.optimum_alive_at_termination);
            }
            TrajectoryTermination::InvariantViolation { .. } => self.invariant_failures += 1,
            TrajectoryTermination::EmergencyTimeout { .. } => self.emergency_timeouts += 1,
        }
        if let Some(regret) = evaluated.survival.final_regret {
            self.regrets.push(regret);
            if self
                .maximum_regret
                .is_none_or(|current| current.cmp_value(regret).is_lt())
            {
                self.maximum_regret = Some(regret);
            }
        }
        if matches!(
            evaluated.survival.divergence,
            DivergenceObservation::NotObservedBeforeTermination
        ) && matches!(
            evaluated.trajectory.termination,
            TrajectoryTermination::Completed
        ) {
            self.support.0.trajectories_never_diverged += 1;
        }
        if let DivergenceObservation::AtStep { step } = evaluated.survival.divergence {
            *self.divergence.entry(step).or_default() += 1;
        }
        let work = evaluated.trajectory.work;
        self.states_expanded = add(self.states_expanded, work.states_expanded)?;
        self.admissible_actions_measured = add(
            self.admissible_actions_measured,
            work.admissible_action_measurements,
        )?;
        self.admissibility_work = add(
            self.admissibility_work,
            work.admissibility_work.deterministic_total().0,
        )?;
        self.representation_work = add(
            self.representation_work,
            evaluated.trajectory.representation_work.0,
        )?;
        self.metric_work = add(self.metric_work, work.metric_work.0)?;
        self.transition_work = add(self.transition_work, work.transition_work.0)?;
        self.tie_break_reliance_count = add(
            self.tie_break_reliance_count,
            evaluated
                .trajectory
                .trace
                .entries
                .iter()
                .filter(|entry| entry.canonical_tiebreak_used)
                .count() as u64,
        )?;
        merge_null(&mut self.null, evaluated.survival.null_differential)?;
        Ok(())
    }

    fn finish(self) -> InterventionDynamicProfile {
        let cells = self
            .cells
            .into_iter()
            .map(|(key, (discrimination, support))| DynamicProfileCell {
                key,
                discrimination: discrimination.finish(),
                support: support.0,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        InterventionDynamicProfile {
            intervention: self.intervention,
            discrimination: self.discrimination.finish(),
            support: self.support.0,
            outcome: OutcomeResourceProfile {
                completed: self.completed,
                dead_ends: self.dead_ends,
                budget_exhaustions: self.budget_exhaustions,
                invariant_failures: self.invariant_failures,
                emergency_timeouts: self.emergency_timeouts,
                summed_normalized_regret: self.regrets.report(),
                maximum_regret: self.maximum_regret,
                states_expanded: self.states_expanded,
                admissible_actions_measured: self.admissible_actions_measured,
                admissibility_work: WorkUnits(self.admissibility_work),
                representation_work: WorkUnits(self.representation_work),
                metric_work: WorkUnits(self.metric_work),
                transition_work: WorkUnits(self.transition_work),
                tie_break_reliance_count: self.tie_break_reliance_count,
                cache_hits: self.cache_hits,
                cache_misses: self.cache_misses,
                optimum_alive_at_budget_exhaustion: self.optimum_alive_at_budget_exhaustion,
            },
            null_differential: self.null,
            first_divergence_histogram: self
                .divergence
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            cells,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct ExactAggregate {
    numerator: BigUnsigned,
    denominator: BigUnsigned,
    count: usize,
}

impl ExactAggregate {
    fn push(&mut self, regret: ExactRegret) {
        if self.count == 0 {
            self.denominator = BigUnsigned::one();
        }
        self.numerator.mul_u64(regret.optimal_cost.get());
        let mut added = self.denominator.clone();
        added.mul_u64(regret.excess_cost);
        self.numerator.add_assign(&added);
        self.denominator.mul_u64(regret.optimal_cost.get());
        self.count += 1;
    }

    fn report(&self) -> DynamicExactRegretAggregate {
        DynamicExactRegretAggregate {
            numerator_hex: self.numerator.hexadecimal(),
            denominator_hex: self.denominator.hexadecimal(),
            sample_count: self.count,
        }
    }

    fn cmp_value(&self, other: &Self) -> Ordering {
        self.numerator
            .mul_big(&other.denominator)
            .cmp(&other.numerator.mul_big(&self.denominator))
    }
}

pub(crate) fn aggregate_exact_regrets(
    regrets: impl Iterator<Item = ExactRegret>,
) -> DynamicExactRegretAggregate {
    let mut aggregate = ExactAggregate::default();
    for regret in regrets {
        aggregate.push(regret);
    }
    aggregate.report()
}

#[derive(Clone, Debug, Default)]
struct CanonicalExactAggregate {
    numerator: BigUnsigned,
    denominator: BigUnsigned,
    count: usize,
}

impl CanonicalExactAggregate {
    fn push(&mut self, regret: ExactRegret) {
        if self.count == 0 {
            self.denominator = BigUnsigned::one();
        }
        let mut numerator = regret.excess_cost;
        let mut denominator = regret.optimal_cost.get();
        let term_gcd = gcd_u64(numerator, denominator);
        numerator /= term_gcd;
        denominator /= term_gcd;
        let common = gcd_u64(self.denominator.mod_u64(denominator), denominator);
        let mut left = self.numerator.clone();
        left.mul_u64(denominator / common);
        let mut right = self.denominator.div_u64_exact(common);
        right.mul_u64(numerator);
        left.add_assign(&right);
        let post = gcd_u64(left.mod_u64(common), common);
        self.numerator = left.div_u64_exact(post);
        self.denominator = self.denominator.div_u64_exact(common);
        self.denominator.mul_u64(denominator);
        self.denominator = self.denominator.div_u64_exact(post);
        self.count += 1;
    }

    fn report(&self) -> DynamicExactRegretAggregate {
        let report = DynamicExactRegretAggregate {
            numerator_hex: self.numerator.hexadecimal(),
            denominator_hex: if self.count == 0 {
                "1".into()
            } else {
                self.denominator.hexadecimal()
            },
            sample_count: self.count,
        };
        debug_assert!(report.validate_canonical().is_ok());
        report
    }
}

pub(crate) fn aggregate_exact_regrets_canonical(
    regrets: impl Iterator<Item = ExactRegret>,
) -> DynamicExactRegretAggregate {
    let mut aggregate = CanonicalExactAggregate::default();
    for regret in regrets {
        aggregate.push(regret);
    }
    aggregate.report()
}

pub(crate) fn compare_exact_regret_aggregates(
    left: &DynamicExactRegretAggregate,
    right: &DynamicExactRegretAggregate,
) -> Ordering {
    ExactAggregate::from_report(left).cmp_value(&ExactAggregate::from_report(right))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct BigUnsigned(Vec<u32>);

impl Ord for BigUnsigned {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for BigUnsigned {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl BigUnsigned {
    fn one() -> Self {
        Self(vec![1])
    }
    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    fn is_even(&self) -> bool {
        self.0.first().is_none_or(|digit| digit & 1 == 0)
    }
    fn shift_right_one(&mut self) {
        let mut carry = 0_u32;
        for digit in self.0.iter_mut().rev() {
            let next = *digit & 1;
            *digit = (*digit >> 1) | (carry << 31);
            carry = next;
        }
        self.normalize();
    }
    fn subtract_assign(&mut self, other: &Self) {
        debug_assert!(&*self >= other);
        let mut borrow = 0_i64;
        for index in 0..self.0.len() {
            let value = i64::from(self.0[index])
                - i64::from(other.0.get(index).copied().unwrap_or(0))
                - borrow;
            if value < 0 {
                self.0[index] = (value + (1_i64 << 32)) as u32;
                borrow = 1;
            } else {
                self.0[index] = value as u32;
                borrow = 0;
            }
        }
        debug_assert_eq!(borrow, 0);
        self.normalize();
    }
    fn coprime(mut left: Self, mut right: Self) -> bool {
        if left.is_zero() || right.is_zero() {
            return false;
        }
        if left.is_even() && right.is_even() {
            return false;
        }
        while left.is_even() {
            left.shift_right_one();
        }
        loop {
            while right.is_even() {
                right.shift_right_one();
            }
            if left > right {
                std::mem::swap(&mut left, &mut right);
            }
            right.subtract_assign(&left);
            if right.is_zero() {
                return left == Self::one();
            }
        }
    }
    fn normalize(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    fn add_assign(&mut self, other: &Self) {
        let length = self.0.len().max(other.0.len());
        self.0.resize(length, 0);
        let mut carry = 0_u64;
        for index in 0..length {
            let sum = u64::from(self.0[index])
                + u64::from(other.0.get(index).copied().unwrap_or(0))
                + carry;
            self.0[index] = sum as u32;
            carry = sum >> 32;
        }
        if carry != 0 {
            self.0.push(carry as u32);
        }
    }
    fn mul_u64(&mut self, multiplier: u64) {
        if multiplier == 0 || self.0.is_empty() {
            self.0.clear();
            return;
        }
        let low = multiplier as u32;
        let high = (multiplier >> 32) as u32;
        let original = self.clone();
        let mut result = original.mul_u32(low);
        if high != 0 {
            let mut shifted = original.mul_u32(high);
            shifted.0.insert(0, 0);
            result.add_assign(&shifted);
        }
        *self = result;
    }
    fn mul_u32(&self, multiplier: u32) -> Self {
        if multiplier == 0 {
            return Self::default();
        }
        let mut result = Vec::with_capacity(self.0.len() + 1);
        let mut carry = 0_u64;
        for digit in &self.0 {
            let product = u64::from(*digit) * u64::from(multiplier) + carry;
            result.push(product as u32);
            carry = product >> 32;
        }
        if carry != 0 {
            result.push(carry as u32);
        }
        Self(result)
    }
    fn mul_big(&self, other: &Self) -> Self {
        if self.0.is_empty() || other.0.is_empty() {
            return Self::default();
        }
        let mut result = vec![0_u32; self.0.len() + other.0.len()];
        for (left_index, left) in self.0.iter().enumerate() {
            let mut carry = 0_u64;
            for (right_index, right) in other.0.iter().enumerate() {
                let index = left_index + right_index;
                let value = u64::from(result[index]) + u64::from(*left) * u64::from(*right) + carry;
                result[index] = value as u32;
                carry = value >> 32;
            }
            let mut index = left_index + other.0.len();
            while carry != 0 {
                if index == result.len() {
                    result.push(0);
                }
                let value = u64::from(result[index]) + carry;
                result[index] = value as u32;
                carry = value >> 32;
                index += 1;
            }
        }
        let mut value = Self(result);
        value.normalize();
        value
    }
    fn mod_u64(&self, divisor: u64) -> u64 {
        assert_ne!(divisor, 0);
        let mut remainder = 0_u128;
        for digit in self.0.iter().rev() {
            remainder = ((remainder << 32) + u128::from(*digit)) % u128::from(divisor);
        }
        remainder as u64
    }
    fn div_u64_exact(&self, divisor: u64) -> Self {
        assert_ne!(divisor, 0);
        let mut quotient = vec![0_u32; self.0.len()];
        let mut remainder = 0_u128;
        for index in (0..self.0.len()).rev() {
            let value = (remainder << 32) + u128::from(self.0[index]);
            quotient[index] = (value / u128::from(divisor)) as u32;
            remainder = value % u128::from(divisor);
        }
        assert_eq!(remainder, 0);
        let mut result = Self(quotient);
        result.normalize();
        result
    }
    fn hexadecimal(&self) -> String {
        if self.0.is_empty() {
            return "0".into();
        }
        let mut digits = self.0.iter().rev();
        let mut output = format!("{:x}", digits.next().unwrap());
        for digit in digits {
            output.push_str(&format!("{digit:08x}"));
        }
        output
    }
}

const fn gcd_u64(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        let next = left % right;
        left = right;
        right = next;
    }
    if left == 0 { 1 } else { left }
}

/// Implements `impl:LAB-ATOMIC-DYNAMIC-METRIC-REPORT` and
/// `impl:LAB-ATOMIC-STATE-MATCHED-COMPLEMENTARITY`.
pub fn build_dynamic_metric_audit_report(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<DynamicMetricAuditReport, DynamicMetricReportError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| DynamicMetricReportError::Corpus)?;
    let interventions = all_metric_interventions().map_err(map_trajectory_error)?;
    let mut accumulators = interventions
        .iter()
        .copied()
        .map(|intervention| (intervention.id(), ProfileAccumulator::new(intervention)))
        .collect::<BTreeMap<_, _>>();
    let mut observations = interventions
        .iter()
        .copied()
        .map(|intervention| {
            (
                intervention.id(),
                BTreeMap::<StateKey, StateObservation>::new(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut depth = BTreeMap::<
        (MetricInterventionId, TspInstanceFamily, u16, u16),
        DepthConditionedSurvival,
    >::new();

    for corpus_instance in corpus.instances.iter() {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| DynamicMetricReportError::Trajectory)?;
        let evaluator =
            EnumeratedOptimalCompletionEvaluator::build(&instance).map_err(map_oracle_error)?;
        for &intervention in interventions.iter() {
            let trajectory = run_metric_intervention(
                corpus_instance.problem_hash,
                corpus_instance.family,
                u32::try_from(corpus_instance.ordinal)
                    .map_err(|_| DynamicMetricReportError::Overflow)?,
                &instance,
                intervention,
                true,
                budget,
            )
            .map_err(map_trajectory_error)?;
            let evaluated = audit_metric_trajectory(&instance, trajectory, &evaluator)
                .map_err(map_oracle_error)?;
            accumulators
                .get_mut(&intervention.id())
                .expect("intervention catalog")
                .observe(&evaluated)?;
            record_state_observations(&mut observations, &evaluated);
            record_depth_profiles(&mut depth, &evaluated);
        }
    }

    let profiles = accumulators
        .into_values()
        .map(ProfileAccumulator::finish)
        .collect::<Vec<_>>();
    let equivalence = ranking_equivalence_classes(&observations);
    let complementarity = complementarity_matrix(&observations);
    let pareto = pareto_report(&profiles);
    let readiness = readiness_evidence(&profiles, &complementarity);
    let placeholder = DynamicMetricReportHash(semantic_identity(
        "loom.lab.atomic.dynamic-metric-report",
        "pending",
    ));
    let mut report = DynamicMetricAuditReport {
        schema_version: 1,
        corpus: corpus.identity,
        intervention_profiles: profiles.into_boxed_slice(),
        depth_conditioned_survival: depth.into_values().collect::<Vec<_>>().into_boxed_slice(),
        ranking_equivalence_classes: equivalence.into_boxed_slice(),
        complementarity: complementarity.into_boxed_slice(),
        pareto: pareto.into_boxed_slice(),
        readiness,
        semantic_hash: placeholder,
    };
    let bytes = serde_json::to_vec(&report).map_err(|_| DynamicMetricReportError::Serialization)?;
    let mut hash = writer("loom.lab.atomic.dynamic-metric-report-v1");
    hash.write_u64(bytes.len() as u64);
    hash.write_str(
        std::str::from_utf8(&bytes).map_err(|_| DynamicMetricReportError::Serialization)?,
    );
    report.semantic_hash = DynamicMetricReportHash(hash.finish());
    Ok(report)
}

fn record_state_observations(
    observations: &mut BTreeMap<MetricInterventionId, BTreeMap<StateKey, StateObservation>>,
    evaluated: &EvaluatedMetricTrajectory,
) {
    let map = observations
        .get_mut(&evaluated.trajectory.intervention.id())
        .expect("intervention catalog");
    for (trace, decision) in evaluated
        .trajectory
        .trace
        .entries
        .iter()
        .zip(evaluated.decisions.iter())
    {
        if decision.surviving_optima_before == 0 {
            continue;
        }
        map.insert(
            StateKey {
                problem: evaluated.trajectory.problem,
                state: trace.semantic_state_fingerprint,
            },
            StateObservation {
                preorder: trace.action_preorder.clone(),
                exposes_support: decision
                    .top_tier_support
                    .exposes_support_preserving_action(),
                counterfactual_rescue: decision.selected_support.preserves_an_optimum()
                    && !decision.null_support.preserves_an_optimum(),
            },
        );
    }
}

fn record_depth_profiles(
    profiles: &mut BTreeMap<
        (MetricInterventionId, TspInstanceFamily, u16, u16),
        DepthConditionedSurvival,
    >,
    evaluated: &EvaluatedMetricTrajectory,
) {
    for depth in 0..evaluated.trajectory.city_count {
        let key = (
            evaluated.trajectory.intervention.id(),
            evaluated.trajectory.family,
            evaluated.trajectory.city_count,
            depth,
        );
        let cell = profiles.entry(key).or_insert(DepthConditionedSurvival {
            intervention: key.0,
            family: key.1,
            city_count: key.2,
            depth,
            trajectories_at_risk: 0,
            optimum_alive: 0,
            budget_censored_before_depth: 0,
            diverged_before_depth: 0,
            other_termination_before_depth: 0,
        });
        if evaluated.trajectory.trace.entries.len() > usize::from(depth) {
            cell.trajectories_at_risk += 1;
            cell.optimum_alive += u64::from(
                evaluated.survival.optimal_tours_surviving_by_step[usize::from(depth)] > 0,
            );
        } else if matches!(
            evaluated.trajectory.termination,
            TrajectoryTermination::BudgetExhausted { .. }
        ) {
            cell.budget_censored_before_depth += 1;
        } else {
            cell.other_termination_before_depth += 1;
        }
        if matches!(evaluated.survival.divergence, DivergenceObservation::AtStep { step } if step < depth)
        {
            cell.diverged_before_depth += 1;
        }
    }
}

fn ranking_equivalence_classes(
    observations: &BTreeMap<MetricInterventionId, BTreeMap<StateKey, StateObservation>>,
) -> Vec<RankingEquivalenceClass> {
    let ids = observations.keys().copied().collect::<Vec<_>>();
    let mut used = BTreeSet::new();
    let mut classes = Vec::new();
    for &left in &ids {
        if used.contains(&left) {
            continue;
        }
        let left_map = &observations[&left];
        let mut members = vec![left];
        used.insert(left);
        for &right in &ids {
            if used.contains(&right) {
                continue;
            }
            let right_map = &observations[&right];
            if left_map.len() == right_map.len()
                && left_map.iter().all(|(key, value)| {
                    right_map
                        .get(key)
                        .is_some_and(|other| other.preorder == value.preorder)
                })
            {
                members.push(right);
                used.insert(right);
            }
        }
        classes.push(RankingEquivalenceClass {
            members: members.into_boxed_slice(),
            states_compared: left_map.len() as u64,
        });
    }
    classes
}

fn complementarity_matrix(
    observations: &BTreeMap<MetricInterventionId, BTreeMap<StateKey, StateObservation>>,
) -> Vec<StateMatchedMetricComplementarity> {
    let ids = observations.keys().copied().collect::<Vec<_>>();
    let mut matrix = Vec::new();
    for left_index in 0..ids.len() {
        for right_index in (left_index + 1)..ids.len() {
            let left = ids[left_index];
            let right = ids[right_index];
            let mut cell = StateMatchedMetricComplementarity {
                left,
                right,
                states_shared: 0,
                left_only_exposes_support_preserving_top_tier: 0,
                right_only_exposes_support_preserving_top_tier: 0,
                both_expose_support_preserving_top_tier: 0,
                neither_exposes_support_preserving_top_tier: 0,
                left_only_counterfactual_rescue_over_null: 0,
                right_only_counterfactual_rescue_over_null: 0,
            };
            for (key, left_observation) in observations[&left].iter() {
                let Some(right_observation) = observations[&right].get(key) else {
                    continue;
                };
                cell.states_shared += 1;
                match (
                    left_observation.exposes_support,
                    right_observation.exposes_support,
                ) {
                    (true, false) => cell.left_only_exposes_support_preserving_top_tier += 1,
                    (false, true) => cell.right_only_exposes_support_preserving_top_tier += 1,
                    (true, true) => cell.both_expose_support_preserving_top_tier += 1,
                    (false, false) => cell.neither_exposes_support_preserving_top_tier += 1,
                }
                cell.left_only_counterfactual_rescue_over_null += u64::from(
                    left_observation.counterfactual_rescue
                        && !right_observation.counterfactual_rescue,
                );
                cell.right_only_counterfactual_rescue_over_null += u64::from(
                    right_observation.counterfactual_rescue
                        && !left_observation.counterfactual_rescue,
                );
            }
            matrix.push(cell);
        }
    }
    matrix
}

fn pareto_report(profiles: &[InterventionDynamicProfile]) -> Vec<ParetoPoint> {
    let exact = profiles
        .iter()
        .map(|profile| ExactAggregate::from_report(&profile.outcome.summed_normalized_regret))
        .collect::<Vec<_>>();
    profiles
        .iter()
        .enumerate()
        .map(|(index, profile)| {
            let work = WorkUnits(
                profile
                    .outcome
                    .admissibility_work
                    .0
                    .saturating_add(profile.outcome.representation_work.0)
                    .saturating_add(profile.outcome.metric_work.0)
                    .saturating_add(profile.outcome.transition_work.0),
            );
            let dominated = profiles.iter().enumerate().any(|(other_index, other)| {
                if index == other_index || profile.outcome.completed != other.outcome.completed {
                    return false;
                }
                let other_work = other
                    .outcome
                    .admissibility_work
                    .0
                    .saturating_add(other.outcome.representation_work.0)
                    .saturating_add(other.outcome.metric_work.0)
                    .saturating_add(other.outcome.transition_work.0);
                let regret_order = exact[other_index].cmp_value(&exact[index]);
                let worst_order = compare_optional_regret(
                    other.outcome.maximum_regret,
                    profile.outcome.maximum_regret,
                );
                let no_worse = regret_order != Ordering::Greater
                    && worst_order != Ordering::Greater
                    && other_work <= work.0
                    && other.outcome.tie_break_reliance_count
                        <= profile.outcome.tie_break_reliance_count;
                let strict = regret_order == Ordering::Less
                    || worst_order == Ordering::Less
                    || other_work < work.0
                    || other.outcome.tie_break_reliance_count
                        < profile.outcome.tie_break_reliance_count;
                no_worse && strict
            });
            ParetoPoint {
                intervention: profile.intervention.id(),
                summed_normalized_regret: profile.outcome.summed_normalized_regret.clone(),
                maximum_regret: profile.outcome.maximum_regret,
                deterministic_work: work,
                tie_break_reliance_count: profile.outcome.tie_break_reliance_count,
                dominated,
            }
        })
        .collect()
}

fn readiness_evidence(
    profiles: &[InterventionDynamicProfile],
    complementarity: &[StateMatchedMetricComplementarity],
) -> B3ReadinessEvidence {
    const REPEATED: u64 = 2;
    let repeated_pairs = complementarity
        .iter()
        .filter(|cell| {
            cell.left_only_exposes_support_preserving_top_tier >= REPEATED
                && cell.right_only_exposes_support_preserving_top_tier >= REPEATED
        })
        .count() as u64;
    let rescues = profiles
        .iter()
        .filter(|profile| profile.null_differential.metric_only_preserves > 0)
        .count() as u64;
    let exclusion = profiles
        .iter()
        .filter(|profile| profile.support.absent_in_bottom_tier > 0)
        .count() as u64;
    let disposition = if repeated_pairs > 0 {
        B3ReadinessDisposition::RepeatedComplementarity
    } else if rescues > 1 {
        B3ReadinessDisposition::InformativeLargelyRedundant
    } else if exclusion > 0 {
        B3ReadinessDisposition::ExclusionSignalWithoutConstruction
    } else {
        B3ReadinessDisposition::NotReady
    };
    B3ReadinessEvidence {
        disposition,
        repeated_complementary_pairs: repeated_pairs,
        interventions_with_metric_only_rescues: rescues,
        interventions_with_absent_bottom_alignment: exclusion,
        repeated_state_threshold: REPEATED,
    }
}

fn compare_optional_regret(left: Option<ExactRegret>, right: Option<ExactRegret>) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.cmp_value(right),
        (None, None) => Ordering::Equal,
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
    }
}

impl ExactAggregate {
    fn from_report(report: &DynamicExactRegretAggregate) -> Self {
        Self {
            numerator: BigUnsigned::from_hex(&report.numerator_hex),
            denominator: BigUnsigned::from_hex(&report.denominator_hex),
            count: report.sample_count,
        }
    }
}

impl BigUnsigned {
    fn from_hex(value: &str) -> Self {
        let mut result = Self::default();
        for byte in value.bytes() {
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a' + 10),
                _ => 0,
            };
            result.mul_u64(16);
            result.add_assign(&Self(vec![digit]));
        }
        result.normalize();
        result
    }
}

fn preorder_fingerprint(preorder: &ActionPreorderSummary) -> StableFingerprint {
    let mut hash = writer("loom.lab.atomic.action-preorder-v1");
    hash.write_u64(preorder.tiers.len() as u64);
    for tier in preorder.tiers.iter() {
        hash.write_u64(tier.len() as u64);
        for edge in tier.iter() {
            hash.write_u32(u32::from(edge.left));
            hash.write_u32(u32::from(edge.right));
        }
    }
    hash.finish()
}

fn merge_null(
    target: &mut NullBaselineDifferential,
    source: NullBaselineDifferential,
) -> Result<(), DynamicMetricReportError> {
    target.metric_only_preserves = add(target.metric_only_preserves, source.metric_only_preserves)?;
    target.null_only_preserves = add(target.null_only_preserves, source.null_only_preserves)?;
    target.both_preserve = add(target.both_preserve, source.both_preserve)?;
    target.neither_preserves = add(target.neither_preserves, source.neither_preserves)?;
    target.decisions_changed_from_null = add(
        target.decisions_changed_from_null,
        source.decisions_changed_from_null,
    )?;
    Ok(())
}

fn add(left: u64, right: u64) -> Result<u64, DynamicMetricReportError> {
    left.checked_add(right)
        .ok_or(DynamicMetricReportError::Overflow)
}
fn map_trajectory_error(_: MetricTrajectoryError) -> DynamicMetricReportError {
    DynamicMetricReportError::Trajectory
}
fn map_oracle_error(_: OracleEvaluationError) -> DynamicMetricReportError {
    DynamicMetricReportError::Oracle
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> ExecutorBudget {
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 10_000_000,
            max_metric_work: WorkUnits(1_000_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }

    #[test]
    fn dynamic_metric_report_is_byte_identical_and_discovery_only() {
        let first =
            build_dynamic_metric_audit_report(&TspCorpusConfig::ci_smoke(), budget()).unwrap();
        let second =
            build_dynamic_metric_audit_report(&TspCorpusConfig::ci_smoke(), budget()).unwrap();
        assert_eq!(first, second);
        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&second).unwrap()
        );
        assert_eq!(first.corpus.corpus_kind, CorpusPartition::Discovery);
        assert_eq!(first.intervention_profiles.len(), 35);
    }

    #[test]
    fn equivalence_and_complementarity_use_identical_semantic_states() {
        let report =
            build_dynamic_metric_audit_report(&TspCorpusConfig::ci_smoke(), budget()).unwrap();
        assert!(
            report
                .ranking_equivalence_classes
                .iter()
                .all(|class| class.states_compared > 0)
        );
        assert!(
            report
                .complementarity
                .iter()
                .all(|cell| cell.states_shared > 0)
        );
    }

    #[test]
    fn exact_regret_aggregates_are_stored_in_reduced_canonical_form() {
        let historical = aggregate_exact_regrets([ExactRegret::new(6, 4).unwrap()].into_iter());
        assert_eq!(
            (
                historical.numerator_hex.as_str(),
                historical.denominator_hex.as_str()
            ),
            ("2", "4")
        );

        let aggregate = aggregate_exact_regrets_canonical(
            [
                ExactRegret::new(6, 4).unwrap(),
                ExactRegret::new(3, 2).unwrap(),
            ]
            .into_iter(),
        );
        assert_eq!(aggregate.numerator_hex, "1");
        assert_eq!(aggregate.denominator_hex, "1");
        assert_eq!(aggregate.sample_count, 2);
        assert!(aggregate.validate_canonical().is_ok());

        let zero = aggregate_exact_regrets_canonical([ExactRegret::new(4, 4).unwrap()].into_iter());
        assert_eq!(
            (zero.numerator_hex.as_str(), zero.denominator_hex.as_str()),
            ("0", "1")
        );
        assert!(zero.validate_canonical().is_ok());

        let noncanonical = DynamicExactRegretAggregate {
            numerator_hex: "2".into(),
            denominator_hex: "4".into(),
            sample_count: 1,
        };
        assert!(noncanonical.validate_canonical().is_err());
    }
}
