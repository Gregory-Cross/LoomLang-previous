use crate::loomlab::fingerprint::{
    StableCorpusHash, StableDecisionVocabularyHash, StableObservationDomainHash, StableProblemHash,
    StableReadinessReportHash, StableRepresentationGraphHash,
    StableRepresentationSchemaFingerprint, semantic_identity,
};
use crate::loomlab::metrics::{
    ExactMetricValue, ExactRatio, ExactRegret, MetricAcquisitionReport, MetricAvailability,
    MetricKey, WorkUnits,
};
use crate::loomlab::representation::{RepresentationArtifactRef, RepresentationSearchStopReason};
use crate::loomlab::tsp::{
    CorpusIdentity, CorpusPartition, CuratedTspKnowledgeSource, DecisionConstructionTrace,
    DecisionOperatorDescriptor, ExactTspError, RepresentationSearchBudget, TspCorpus,
    TspCorpusConfig, TspDecisionOperator, TspGenerationParameters, TspInstanceFamily,
    construct_tsp_representation_graph, decision_operator_descriptors, decision_vocabulary_hash,
    exhaustive_tsp, generate_corpus, generate_research_corpora,
    generate_structural_extreme_corpora_v2, held_karp, observe_deployable_metrics_with_acquisition,
    run_grounded_heuristic, validate_tsp_representation_result,
};
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

pub const READINESS_REPORT_SCHEMA_VERSION: u32 = 2;
pub const BUDGET_CONSTRAINED_ORACLE_WORK_LIMIT: WorkUnits = WorkUnits(2_048);
pub const DECISION_VOCABULARY_WORK_BUDGETS: [WorkUnits; 3] =
    [WorkUnits(64), WorkUnits(256), WorkUnits(2_048)];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TspDecisionEvaluation {
    pub operator: TspDecisionOperator,
    pub tour_cost: u64,
    pub optimal_cost: u64,
    pub absolute_regret: u64,
    pub normalized_regret: ExactRegret,
    pub approximation_ratio: ExactRatio,
    pub deterministic_work: WorkUnits,
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub allocations: u64,
    pub peak_bytes: u64,
    pub decision_rank: u16,
    pub tied_for_best: bool,
    pub strict_best: bool,
    pub construction_trace: DecisionConstructionTrace,
    pub two_opt: Option<TwoOptAuditSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwoOptAuditSummary {
    pub iterations: u64,
    pub candidate_swaps_examined: u64,
    pub improving_swaps_found: u64,
    pub swaps_committed: u64,
    pub initial_cost: u64,
    pub final_cost: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InstanceMetricValue {
    pub metric: MetricKey,
    pub value: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TspInstanceAudit {
    /// Generator family is research provenance and is not policy-facing input.
    pub research_family: TspInstanceFamily,
    /// Generator parameters are research provenance and are not policy-facing input.
    pub research_generator_parameters: TspGenerationParameters,
    pub city_count: usize,
    pub ordinal: usize,
    pub problem_hash: StableProblemHash,
    pub representation_graph_hash: StableRepresentationGraphHash,
    pub admitted_schema_fingerprints: Box<[StableRepresentationSchemaFingerprint]>,
    pub admitted_views: usize,
    pub adapter_rejections: usize,
    pub search_stop: String,
    pub metric_values: Box<[InstanceMetricValue]>,
    pub metric_acquisition: Box<[MetricAcquisitionReport]>,
    pub representation_work: WorkUnits,
    pub exact_solver_work: WorkUnits,
    pub brute_force_cross_checked: bool,
    pub decisions: Box<[TspDecisionEvaluation]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CorpusCellCount {
    pub partition: CorpusPartition,
    pub family: TspInstanceFamily,
    pub city_count: usize,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RepresentationCoverage {
    pub schema: String,
    pub schema_fingerprint: StableRepresentationSchemaFingerprint,
    pub family: TspInstanceFamily,
    pub admitted_instances: usize,
    pub total_instances: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricProfile {
    pub metric: MetricKey,
    pub availability: MetricAvailability,
    pub source_representations: Box<[String]>,
    pub observation_count: usize,
    pub distinct_values: usize,
    pub minimum: Option<u64>,
    pub maximum: Option<u64>,
    pub missing_observations: usize,
    pub total_construction_work: WorkUnits,
    pub total_metric_work: WorkUnits,
    pub constant_globally: bool,
    pub constant_within_every_family: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExactSignedRational {
    pub numerator: i128,
    pub denominator: u128,
}

impl ExactSignedRational {
    fn new(numerator: i128, denominator: i128) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let (numerator, denominator) = if denominator < 0 {
            (numerator.checked_neg()?, denominator.checked_neg()?)
        } else {
            (numerator, denominator)
        };
        let divisor = gcd_u128(numerator.unsigned_abs(), denominator as u128).max(1);
        Some(Self {
            numerator: numerator / divisor as i128,
            denominator: denominator as u128 / divisor,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CorpusAffineEquivalence {
    pub left: MetricKey,
    pub right: MetricKey,
    pub scale: ExactSignedRational,
    pub offset: ExactSignedRational,
    pub corpus: StableCorpusHash,
    pub shared_observation_domain: StableObservationDomainHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExactRegretAggregate {
    pub numerator_hex: String,
    pub denominator_hex: String,
    pub sample_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeuristicProfile {
    pub operator: TspDecisionOperator,
    pub strict_wins: usize,
    pub tied_wins: usize,
    pub losses: usize,
    pub summed_normalized_regret: ExactRegretAggregate,
    pub mean_normalized_regret: ExactRegretAggregate,
    pub median_regret: ExactRegret,
    pub maximum_regret: ExactRegret,
    pub deterministic_work: WorkUnits,
    pub allocations: u64,
    pub two_opt_candidates_examined: u64,
    pub two_opt_swaps_committed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AggregateDecisionCost {
    pub normalized_regret: ExactRegretAggregate,
    pub maximum_regret: ExactRegret,
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub decision_work: WorkUnits,
    pub allocations: u64,
    pub peak_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AggregateDecisionGain {
    pub fixed_cost: AggregateDecisionCost,
    pub selected_cost: AggregateDecisionCost,
    pub instances_strictly_improved: usize,
    pub strictly_better: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectorDecisionTrace {
    pub operator: TspDecisionOperator,
    pub tour_cost: u64,
    pub deterministic_work: WorkUnits,
    pub representation_work: WorkUnits,
    pub metric_work: WorkUnits,
    pub allocations: u64,
    pub construction_trace: DecisionConstructionTrace,
    pub two_opt: Option<TwoOptAuditSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectorHeadroomCase {
    pub problem: StableProblemHash,
    /// Research-only provenance. This field is excluded from deployable snapshots.
    pub research_family: TspInstanceFamily,
    /// Research-only provenance. This field is excluded from deployable snapshots.
    pub research_generator_parameters: TspGenerationParameters,
    pub city_count: usize,
    pub ordinal: usize,
    pub fixed_decision: TspDecisionOperator,
    pub fixed_cost: u64,
    pub oracle_decision: TspDecisionOperator,
    pub oracle_cost: u64,
    pub absolute_gain: u64,
    pub exact_relative_gain: ExactRatio,
    pub admitted_representations: Box<[StableRepresentationSchemaFingerprint]>,
    pub deployable_metrics: Box<[InstanceMetricValue]>,
    pub decision_traces: Box<[SelectorDecisionTrace]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectorMetricRange {
    pub metric: MetricKey,
    pub minimum: Option<u64>,
    pub maximum: Option<u64>,
    pub observed_cases: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectorExceptionPattern {
    pub one_alternative_wins_every_case: Option<TspDecisionOperator>,
    pub one_family_contains_every_case: Option<TspInstanceFamily>,
    pub one_city_count_contains_every_case: Option<usize>,
    pub deployable_metric_ranges: Box<[SelectorMetricRange]>,
    pub all_gains_are_one_unit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectorHeadroom {
    pub strict_improvement_instances: usize,
    pub total_absolute_gain: u128,
    pub total_exact_relative_gain: ExactRegretAggregate,
    pub maximum_instance_gain: ExactRatio,
    pub median_positive_gain: Option<ExactRatio>,
    pub fixed_quality_outcome: AggregateDecisionCost,
    pub oracle_quality_outcome: AggregateDecisionCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FixedDecisionDominanceAudit {
    pub decision: TspDecisionOperator,
    pub unique_wins: usize,
    pub tied_wins: usize,
    pub losses: usize,
    pub base_tours_improved_by_two_opt: usize,
    pub average_committed_two_opt_moves: ExactRatio,
    pub worst_regret: ExactRegret,
    pub families_where_never_loses: Box<[TspInstanceFamily]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetConstrainedOracle {
    pub max_total_work_per_instance: WorkUnits,
    pub feasible_instances: usize,
    pub cost: AggregateDecisionCost,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetedDecisionResult {
    pub max_work_per_instance: WorkUnits,
    pub decision: Option<TspDecisionOperator>,
    pub outcome: Option<AggregateDecisionCost>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetedOracleOutcome {
    pub max_work_per_instance: WorkUnits,
    pub feasible_instances: usize,
    pub outcome: AggregateDecisionCost,
    pub improves_over_best_fixed_quality: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionWinProfile {
    pub decision: TspDecisionOperator,
    pub strict_wins: usize,
    pub tied_wins: usize,
    pub losses: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PairwiseDecisionDominance {
    pub left: TspDecisionOperator,
    pub right: TspDecisionOperator,
    pub left_quality_wins: usize,
    pub right_quality_wins: usize,
    pub quality_ties: usize,
    pub left_pareto_dominates: usize,
    pub right_pareto_dominates: usize,
    pub incomparable: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionVocabularyAudit {
    pub corpus_hash: StableCorpusHash,
    pub decision_vocabulary_hash: StableDecisionVocabularyHash,
    pub descriptors: Box<[DecisionOperatorDescriptor]>,
    pub decision_profiles: Box<[HeuristicProfile]>,
    pub best_fixed_quality_decision: TspDecisionOperator,
    pub best_fixed_budgeted_decisions: Box<[BudgetedDecisionResult]>,
    pub quality_oracle: AggregateDecisionCost,
    pub budgeted_oracles: Box<[BudgetedOracleOutcome]>,
    pub strict_winner_distribution: Box<[DecisionWinProfile]>,
    pub pairwise_dominance: Box<[PairwiseDecisionDominance]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReadinessPredicate {
    HasRepresentation {
        schema: StableRepresentationSchemaFingerprint,
        acquisition_work: WorkUnits,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartitionSignal {
    pub predicate: ReadinessPredicate,
    pub left_support: usize,
    pub right_support: usize,
    pub left_city_sizes: Box<[usize]>,
    pub right_city_sizes: Box<[usize]>,
    pub left_best_decision: TspDecisionOperator,
    pub right_best_decision: TspDecisionOperator,
    pub improvement_over_fixed: AggregateDecisionGain,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadinessFailure {
    InsufficientRepeatedDecisionHeterogeneity,
    NoQualityOracleHeadroom,
    NoBudgetConstrainedOracleHeadroom,
    NoDeployablePartitionSignal,
    WinnerSignalDoesNotSpanSizes,
    NonDeployableMetric,
    UnattributedAcquisitionWork,
    ExactCrossCheckIncomplete,
    NonFixpointRepresentationSearch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PolicyInductionReadiness {
    Ready,
    NotReady { reasons: Box<[ReadinessFailure]> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyInductionReadinessReport {
    pub schema_version: u32,
    pub discovery_corpus: CorpusIdentity,
    pub adversarial_corpus: CorpusIdentity,
    pub sealed_corpus: CorpusIdentity,
    pub instances_by_family_and_size: Box<[CorpusCellCount]>,
    pub representation_coverage: Box<[RepresentationCoverage]>,
    pub metric_profiles: Box<[MetricProfile]>,
    pub exact_duplicate_metric_columns: Box<[(MetricKey, MetricKey)]>,
    pub affine_observational_equivalences: Box<[CorpusAffineEquivalence]>,
    pub heuristic_profiles: Box<[HeuristicProfile]>,
    pub best_fixed_decision: TspDecisionOperator,
    pub best_fixed_cost: AggregateDecisionCost,
    pub quality_oracle_cost: AggregateDecisionCost,
    pub selector_headroom: AggregateDecisionGain,
    pub selector_headroom_cases: Box<[SelectorHeadroomCase]>,
    pub selector_exception_pattern: SelectorExceptionPattern,
    pub selector_headroom_detail: SelectorHeadroom,
    pub fixed_decision_dominance: FixedDecisionDominanceAudit,
    pub budget_constrained_oracle: BudgetConstrainedOracle,
    pub decision_vocabulary_audit: DecisionVocabularyAudit,
    pub candidate_partition_signals: Box<[PartitionSignal]>,
    pub exact_cross_check_count: usize,
    pub ordinary_fixpoint_count: usize,
    pub instance_audits: Box<[TspInstanceAudit]>,
    pub readiness: PolicyInductionReadiness,
    pub semantic_hash: StableReadinessReportHash,
}

#[derive(Clone, Debug)]
struct ExactAggregate {
    numerator: BigUnsigned,
    denominator: BigUnsigned,
    count: usize,
}

impl ExactAggregate {
    fn from_regrets(regrets: impl IntoIterator<Item = ExactRegret>) -> Self {
        let mut numerator = BigUnsigned::zero();
        let mut denominator = BigUnsigned::one();
        let mut count = 0;
        for regret in regrets {
            numerator.mul_u64(regret.optimal_cost.get());
            let mut added = denominator.clone();
            added.mul_u64(regret.excess_cost);
            numerator.add_assign(&added);
            denominator.mul_u64(regret.optimal_cost.get());
            count += 1;
        }
        Self {
            numerator,
            denominator,
            count,
        }
    }

    fn from_ratios(ratios: impl IntoIterator<Item = ExactRatio>) -> Self {
        let mut numerator = BigUnsigned::zero();
        let mut denominator = BigUnsigned::one();
        let mut count = 0;
        for ratio in ratios {
            numerator.mul_u64(ratio.denominator);
            let mut added = denominator.clone();
            added.mul_u64(ratio.numerator);
            numerator.add_assign(&added);
            denominator.mul_u64(ratio.denominator);
            count += 1;
        }
        Self {
            numerator,
            denominator,
            count,
        }
    }

    fn cmp_value(&self, other: &Self) -> Ordering {
        self.numerator
            .mul_big(&other.denominator)
            .cmp(&other.numerator.mul_big(&self.denominator))
    }

    fn report(&self, mean: bool) -> ExactRegretAggregate {
        let mut denominator = self.denominator.clone();
        if mean {
            denominator.mul_u64(self.count as u64);
        }
        ExactRegretAggregate {
            numerator_hex: self.numerator.hexadecimal(),
            denominator_hex: denominator.hexadecimal(),
            sample_count: self.count,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
    fn zero() -> Self {
        Self(Vec::new())
    }

    fn one() -> Self {
        Self(vec![1])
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
            return Self::zero();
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
            return Self::zero();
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
                let value = u64::from(result[index]) + carry;
                result[index] = value as u32;
                carry = value >> 32;
                index += 1;
                if index == result.len() && carry != 0 {
                    result.push(0);
                }
            }
        }
        let mut value = Self(result);
        value.normalize();
        value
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

/// Implements `impl:LAB-POLICY-READINESS-AUDIT`.
pub fn build_policy_induction_readiness_report(
    config: &TspCorpusConfig,
) -> Result<PolicyInductionReadinessReport, ExactTspError> {
    let (discovery, adversarial, sealed) = match config.profile {
        crate::loomlab::tsp::CorpusProfile::ResearchBaseline => {
            let [discovery, adversarial, sealed] =
                generate_research_corpora().map_err(|_| ExactTspError::InvalidCorpus)?;
            (discovery, adversarial, sealed)
        }
        crate::loomlab::tsp::CorpusProfile::StructuralExtremesV2 => {
            let [discovery, adversarial, sealed] = generate_structural_extreme_corpora_v2()
                .map_err(|_| ExactTspError::InvalidCorpus)?;
            (discovery, adversarial, sealed)
        }
        crate::loomlab::tsp::CorpusProfile::CiSmoke => (
            generate_corpus(config, CorpusPartition::Discovery),
            generate_corpus(config, CorpusPartition::Adversarial),
            generate_corpus(config, CorpusPartition::SealedEvaluation),
        ),
    };
    let knowledge = CuratedTspKnowledgeSource::new(false);
    let mut audits = Vec::with_capacity(discovery.instances.len());
    let mut exact_cross_check_count = 0;
    for corpus_instance in &discovery.instances {
        let result = construct_tsp_representation_graph(
            corpus_instance.instance.clone(),
            &knowledge,
            RepresentationSearchBudget {
                max_views: 16,
                max_edges: 24,
                max_adapter_executions: 32,
                max_depth: 6,
                optional_elapsed_limit: None,
            },
        )
        .map_err(|_| ExactTspError::InvalidCorpus)?;
        validate_tsp_representation_result(&result, &knowledge)
            .map_err(|_| ExactTspError::InvalidCorpus)?;
        if result.stop_reason != RepresentationSearchStopReason::CatalogFixpointReached {
            return Err(ExactTspError::InvalidCorpus);
        }
        let matrix_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.matrix)
            .ok_or(ExactTspError::InvalidCorpus)?;
        let RepresentationArtifactRef::DistanceMatrix(matrix_id) = matrix_view.artifact else {
            return Err(ExactTspError::InvalidCorpus);
        };
        let mst_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.mst)
            .ok_or(ExactTspError::InvalidCorpus)?;
        let RepresentationArtifactRef::MinimumSpanningTree(mst_id) = mst_view.artifact else {
            return Err(ExactTspError::InvalidCorpus);
        };
        let point_view = result
            .graph
            .views
            .values()
            .find(|view| view.schema == knowledge.schemas.rectilinear_points);
        let point_input = point_view.map(|view| {
            let RepresentationArtifactRef::RectilinearPoints(points_id) = view.artifact else {
                unreachable!("validated point schema")
            };
            (
                &result.artifacts.rectilinear_points[points_id],
                view.stable_hash,
            )
        });
        let matrix = &result.artifacts.distance_matrices[matrix_id];
        let observed = observe_deployable_metrics_with_acquisition(
            matrix,
            matrix_view.stable_hash,
            Some((
                &result.artifacts.minimum_spanning_trees[mst_id],
                mst_view.stable_hash,
            )),
            point_input,
        );
        observed
            .bundle
            .validate_deployable()
            .map_err(|_| ExactTspError::InvalidCorpus)?;
        validate_acquisition_reports(&observed.acquisition)?;
        let optimum = held_karp(matrix)?;
        let should_cross_check = corpus_instance.city_count <= 7
            || (corpus_instance.city_count == 8 && corpus_instance.ordinal == 0);
        if should_cross_check {
            if exhaustive_tsp(matrix)?.cost != optimum.cost {
                return Err(ExactTspError::InvalidCorpus);
            }
            exact_cross_check_count += 1;
        }
        let mut heuristic_tours = Vec::new();
        for operator in TspDecisionOperator::ALL {
            heuristic_tours.push(run_grounded_heuristic(
                matrix,
                Some(&result.artifacts.minimum_spanning_trees[mst_id]),
                operator,
            )?);
        }
        let best_cost = heuristic_tours
            .iter()
            .map(|tour| tour.cost)
            .min()
            .ok_or(ExactTspError::InvalidCorpus)?;
        let best_count = heuristic_tours
            .iter()
            .filter(|tour| tour.cost == best_cost)
            .count();
        let mut ordered_costs = heuristic_tours
            .iter()
            .map(|tour| tour.cost)
            .collect::<Vec<_>>();
        ordered_costs.sort_unstable();
        ordered_costs.dedup();
        let decisions = heuristic_tours
            .into_iter()
            .map(|tour| {
                let trace = tour.two_opt_trace.as_ref().map(|trace| TwoOptAuditSummary {
                    iterations: trace.iterations,
                    candidate_swaps_examined: trace.candidate_swaps_examined,
                    improving_swaps_found: trace.improving_swaps_found,
                    swaps_committed: trace.swaps_committed,
                    initial_cost: trace.initial_cost,
                    final_cost: trace.final_cost,
                });
                TspDecisionEvaluation {
                    operator: tour.operator,
                    tour_cost: tour.cost,
                    optimal_cost: optimum.cost,
                    absolute_regret: tour.cost - optimum.cost,
                    normalized_regret: ExactRegret::new(tour.cost, optimum.cost)
                        .expect("positive exact optimum"),
                    approximation_ratio: ExactRatio::new(tour.cost, optimum.cost)
                        .expect("positive exact optimum"),
                    deterministic_work: WorkUnits(tour.deterministic_work),
                    representation_work: WorkUnits(tour.representation_work),
                    metric_work: WorkUnits(tour.metric_work),
                    allocations: tour.allocations,
                    peak_bytes: tour.peak_bytes,
                    decision_rank: ordered_costs.binary_search(&tour.cost).expect("known cost")
                        as u16
                        + 1,
                    tied_for_best: tour.cost == best_cost,
                    strict_best: tour.cost == best_cost && best_count == 1,
                    construction_trace: tour.construction_trace,
                    two_opt: trace,
                }
            })
            .collect::<Vec<_>>();
        let metric_values = observed
            .bundle
            .observations
            .iter()
            .filter_map(|observation| match observation.value {
                ExactMetricValue::Integer(value) => Some(InstanceMetricValue {
                    metric: observation.metric,
                    value,
                }),
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut admitted_schema_fingerprints = result
            .graph
            .views
            .values()
            .map(|view| view.schema_fingerprint)
            .collect::<Vec<_>>();
        admitted_schema_fingerprints.sort_unstable();
        admitted_schema_fingerprints.dedup();
        audits.push(TspInstanceAudit {
            research_family: corpus_instance.family,
            research_generator_parameters: corpus_instance.parameters.clone(),
            city_count: corpus_instance.city_count,
            ordinal: corpus_instance.ordinal,
            problem_hash: corpus_instance.problem_hash,
            representation_graph_hash: result.graph.stable_hash(),
            admitted_schema_fingerprints: admitted_schema_fingerprints.into_boxed_slice(),
            admitted_views: result.graph.views.len(),
            adapter_rejections: result
                .acquisition_traces
                .iter()
                .filter(|trace| !trace.published)
                .count(),
            search_stop: format!("{:?}", result.stop_reason),
            metric_values: metric_values.into_boxed_slice(),
            metric_acquisition: observed.acquisition,
            representation_work: WorkUnits(result.adapter_executions as u64),
            exact_solver_work: WorkUnits(optimum.work),
            brute_force_cross_checked: should_cross_check,
            decisions: decisions.into_boxed_slice(),
        });
    }
    finalize_report(
        discovery,
        adversarial,
        sealed,
        audits,
        exact_cross_check_count,
        &knowledge,
    )
}

fn finalize_report(
    discovery: TspCorpus,
    adversarial: TspCorpus,
    sealed: TspCorpus,
    audits: Vec<TspInstanceAudit>,
    exact_cross_check_count: usize,
    knowledge: &CuratedTspKnowledgeSource,
) -> Result<PolicyInductionReadinessReport, ExactTspError> {
    let cell_counts = corpus_cell_counts(&discovery, &adversarial, &sealed);
    let representation_coverage = representation_coverage(&audits, knowledge);
    let metric_profiles = metric_profiles(&audits);
    let columns = metric_columns(&audits);
    let exact_duplicates = exact_duplicate_columns(&columns);
    let affine = affine_equivalences(&columns, discovery.identity.corpus_hash, &audits);
    let heuristic_profiles = heuristic_profiles(&audits);
    let best_fixed_decision = best_fixed_decision(&audits);
    let best_fixed_cost = aggregate_for_operator(&audits, best_fixed_decision);
    let (quality_oracle_cost, quality_choices) = quality_oracle(&audits);
    let selector_headroom = gain_against_fixed(
        &audits,
        &best_fixed_cost,
        quality_oracle_cost.clone(),
        &quality_choices,
        best_fixed_decision,
    );
    let selector_headroom_cases =
        selector_headroom_cases(&audits, best_fixed_decision, &quality_choices);
    let selector_exception_pattern = selector_exception_pattern(&selector_headroom_cases);
    let selector_headroom_detail = selector_headroom_detail(
        &selector_headroom_cases,
        best_fixed_cost.clone(),
        quality_oracle_cost.clone(),
    );
    let fixed_decision_dominance =
        fixed_decision_dominance(&audits, &heuristic_profiles, best_fixed_decision);
    let budget_constrained_oracle = budget_oracle(&audits, BUDGET_CONSTRAINED_ORACLE_WORK_LIMIT);
    let decision_vocabulary_audit = decision_vocabulary_audit(
        &audits,
        knowledge,
        discovery.identity.corpus_hash,
        &heuristic_profiles,
        best_fixed_decision,
        &best_fixed_cost,
        &quality_oracle_cost,
    );
    let candidate_partition_signals =
        representation_partition_signals(&audits, knowledge, best_fixed_decision, &best_fixed_cost);
    let mut failures = Vec::new();
    if heuristic_profiles
        .iter()
        .filter(|profile| profile.strict_wins >= 5)
        .count()
        < 2
    {
        failures.push(ReadinessFailure::InsufficientRepeatedDecisionHeterogeneity);
    }
    if !selector_headroom.strictly_better {
        failures.push(ReadinessFailure::NoQualityOracleHeadroom);
    }
    if !decision_vocabulary_audit
        .budgeted_oracles
        .iter()
        .any(|oracle| oracle.improves_over_best_fixed_quality)
    {
        failures.push(ReadinessFailure::NoBudgetConstrainedOracleHeadroom);
    }
    if candidate_partition_signals.is_empty() {
        failures.push(ReadinessFailure::NoDeployablePartitionSignal);
    } else if candidate_partition_signals
        .iter()
        .all(|signal| signal.left_city_sizes.len() < 2 || signal.right_city_sizes.len() < 2)
    {
        failures.push(ReadinessFailure::WinnerSignalDoesNotSpanSizes);
    }
    if metric_profiles
        .iter()
        .any(|profile| !profile.availability.deployable())
    {
        failures.push(ReadinessFailure::NonDeployableMetric);
    }
    if audits
        .iter()
        .any(|audit| validate_acquisition_reports(&audit.metric_acquisition).is_err())
    {
        failures.push(ReadinessFailure::UnattributedAcquisitionWork);
    }
    let expected_cross_checks = audits
        .iter()
        .filter(|audit| audit.city_count <= 7 || (audit.city_count == 8 && audit.ordinal == 0))
        .count();
    if exact_cross_check_count != expected_cross_checks {
        failures.push(ReadinessFailure::ExactCrossCheckIncomplete);
    }
    let ordinary_fixpoint_count = audits
        .iter()
        .filter(|audit| audit.search_stop == "CatalogFixpointReached")
        .count();
    if ordinary_fixpoint_count != audits.len() {
        failures.push(ReadinessFailure::NonFixpointRepresentationSearch);
    }
    let readiness = if failures.is_empty() {
        PolicyInductionReadiness::Ready
    } else {
        PolicyInductionReadiness::NotReady {
            reasons: failures.into_boxed_slice(),
        }
    };
    let mut report = PolicyInductionReadinessReport {
        schema_version: READINESS_REPORT_SCHEMA_VERSION,
        discovery_corpus: discovery.identity,
        adversarial_corpus: adversarial.identity,
        sealed_corpus: sealed.identity,
        instances_by_family_and_size: cell_counts.into_boxed_slice(),
        representation_coverage: representation_coverage.into_boxed_slice(),
        metric_profiles: metric_profiles.into_boxed_slice(),
        exact_duplicate_metric_columns: exact_duplicates.into_boxed_slice(),
        affine_observational_equivalences: affine.into_boxed_slice(),
        heuristic_profiles: heuristic_profiles.into_boxed_slice(),
        best_fixed_decision,
        best_fixed_cost,
        quality_oracle_cost,
        selector_headroom,
        selector_headroom_cases: selector_headroom_cases.into_boxed_slice(),
        selector_exception_pattern,
        selector_headroom_detail,
        fixed_decision_dominance,
        budget_constrained_oracle,
        decision_vocabulary_audit,
        candidate_partition_signals: candidate_partition_signals.into_boxed_slice(),
        exact_cross_check_count,
        ordinary_fixpoint_count,
        instance_audits: audits.into_boxed_slice(),
        readiness,
        semantic_hash: StableReadinessReportHash(semantic_identity(
            "loom.lab.readiness-placeholder",
            "pending",
        )),
    };
    let semantic = serde_json::to_string(&report).map_err(|_| ExactTspError::InvalidCorpus)?;
    report.semantic_hash = StableReadinessReportHash(semantic_identity(
        "loom.lab.policy-readiness-report",
        &semantic,
    ));
    Ok(report)
}

fn validate_acquisition_reports(reports: &[MetricAcquisitionReport]) -> Result<(), ExactTspError> {
    let mut sources = BTreeSet::new();
    for report in reports {
        let first = sources.insert(report.source_representation.clone());
        if first == report.reused_existing_representation
            || report.construction_work_charged.0 != u64::from(first)
            || report.metric_work_charged.0 == 0
        {
            return Err(ExactTspError::InvalidCorpus);
        }
    }
    Ok(())
}

fn corpus_cell_counts(
    corpora: &TspCorpus,
    adversarial: &TspCorpus,
    sealed: &TspCorpus,
) -> Vec<CorpusCellCount> {
    let mut counts = BTreeMap::new();
    for instance in corpora
        .instances
        .iter()
        .chain(adversarial.instances.iter())
        .chain(sealed.instances.iter())
    {
        *counts
            .entry((instance.partition, instance.family, instance.city_count))
            .or_insert(0) += 1;
    }
    counts
        .into_iter()
        .map(|((partition, family, city_count), count)| CorpusCellCount {
            partition,
            family,
            city_count,
            count,
        })
        .collect()
}

fn representation_coverage(
    audits: &[TspInstanceAudit],
    knowledge: &CuratedTspKnowledgeSource,
) -> Vec<RepresentationCoverage> {
    let mut result = Vec::new();
    for family in TspInstanceFamily::ALL {
        let family_audits = audits
            .iter()
            .filter(|audit| audit.research_family == family)
            .collect::<Vec<_>>();
        for (schema, fingerprint) in [
            (
                "TspOptimizationProblem",
                knowledge.schema_fingerprint(knowledge.schemas.problem),
            ),
            (
                "SymmetricDistanceMatrix",
                knowledge.schema_fingerprint(knowledge.schemas.matrix),
            ),
            (
                "MinimumSpanningTree",
                knowledge.schema_fingerprint(knowledge.schemas.mst),
            ),
            (
                "RectilinearPointConfiguration2D",
                knowledge.schema_fingerprint(knowledge.schemas.rectilinear_points),
            ),
        ] {
            let present = family_audits
                .iter()
                .filter(|audit| audit.admitted_schema_fingerprints.contains(&fingerprint))
                .count();
            result.push(RepresentationCoverage {
                schema: schema.into(),
                schema_fingerprint: fingerprint,
                family,
                admitted_instances: present,
                total_instances: family_audits.len(),
            });
        }
    }
    result
}

fn metric_columns(audits: &[TspInstanceAudit]) -> BTreeMap<MetricKey, Vec<Option<u64>>> {
    MetricKey::DEPLOYABLE
        .into_iter()
        .map(|metric| {
            let column = audits
                .iter()
                .map(|audit| {
                    audit
                        .metric_values
                        .iter()
                        .find(|value| value.metric == metric)
                        .map(|value| value.value)
                })
                .collect();
            (metric, column)
        })
        .collect()
}

fn metric_profiles(audits: &[TspInstanceAudit]) -> Vec<MetricProfile> {
    let columns = metric_columns(audits);
    MetricKey::DEPLOYABLE
        .into_iter()
        .map(|metric| {
            let column = &columns[&metric];
            let values = column.iter().flatten().copied().collect::<Vec<_>>();
            let distinct = values.iter().copied().collect::<BTreeSet<_>>();
            let sources = audits
                .iter()
                .flat_map(|audit| &audit.metric_acquisition)
                .filter(|report| report.metric == metric)
                .map(|report| report.source_representation.clone())
                .collect::<BTreeSet<_>>();
            let constant_within_every_family = TspInstanceFamily::ALL.into_iter().all(|family| {
                let family_values = audits
                    .iter()
                    .zip(column)
                    .filter(|(audit, _)| audit.research_family == family)
                    .filter_map(|(_, value)| *value)
                    .collect::<BTreeSet<_>>();
                family_values.len() <= 1
            });
            MetricProfile {
                metric,
                availability: metric.availability(),
                source_representations: sources.into_iter().collect(),
                observation_count: values.len(),
                distinct_values: distinct.len(),
                minimum: values.iter().copied().min(),
                maximum: values.iter().copied().max(),
                missing_observations: column.iter().filter(|value| value.is_none()).count(),
                total_construction_work: WorkUnits(
                    audits
                        .iter()
                        .flat_map(|audit| &audit.metric_acquisition)
                        .filter(|report| report.metric == metric)
                        .map(|report| report.construction_work_charged.0)
                        .sum(),
                ),
                total_metric_work: WorkUnits(
                    audits
                        .iter()
                        .flat_map(|audit| &audit.metric_acquisition)
                        .filter(|report| report.metric == metric)
                        .map(|report| report.metric_work_charged.0)
                        .sum(),
                ),
                constant_globally: distinct.len() <= 1,
                constant_within_every_family,
            }
        })
        .collect()
}

fn exact_duplicate_columns(
    columns: &BTreeMap<MetricKey, Vec<Option<u64>>>,
) -> Vec<(MetricKey, MetricKey)> {
    let metrics = columns.keys().copied().collect::<Vec<_>>();
    let mut result = Vec::new();
    for (left_index, left) in metrics.iter().enumerate() {
        for right in metrics.iter().skip(left_index + 1) {
            if columns[left] == columns[right] {
                result.push((*left, *right));
            }
        }
    }
    result
}

fn affine_equivalences(
    columns: &BTreeMap<MetricKey, Vec<Option<u64>>>,
    corpus: StableCorpusHash,
    audits: &[TspInstanceAudit],
) -> Vec<CorpusAffineEquivalence> {
    let metrics = columns.keys().copied().collect::<Vec<_>>();
    let mut result = Vec::new();
    for (left_index, left) in metrics.iter().enumerate() {
        for right in metrics.iter().skip(left_index + 1) {
            let left_column = &columns[left];
            let right_column = &columns[right];
            if left_column.iter().map(Option::is_some).collect::<Vec<_>>()
                != right_column.iter().map(Option::is_some).collect::<Vec<_>>()
            {
                continue;
            }
            let paired = left_column
                .iter()
                .zip(right_column)
                .filter_map(|(left, right)| Some((i128::from((*left)?), i128::from((*right)?))))
                .collect::<Vec<_>>();
            if paired.len() < 2
                || paired
                    .iter()
                    .map(|pair| pair.0)
                    .collect::<BTreeSet<_>>()
                    .len()
                    <= 1
                || paired
                    .iter()
                    .map(|pair| pair.1)
                    .collect::<BTreeSet<_>>()
                    .len()
                    <= 1
            {
                continue;
            }
            let Some((first, second)) = paired
                .iter()
                .enumerate()
                .flat_map(|(index, first)| {
                    paired
                        .iter()
                        .skip(index + 1)
                        .map(move |second| (first, second))
                })
                .find(|(first, second)| first.1 != second.1)
            else {
                continue;
            };
            let Some(scale) = ExactSignedRational::new(first.0 - second.0, first.1 - second.1)
            else {
                continue;
            };
            let offset_numerator = first
                .0
                .checked_mul(scale.denominator as i128)
                .and_then(|value| value.checked_sub(scale.numerator.checked_mul(first.1)?));
            let Some(offset) = offset_numerator.and_then(|numerator| {
                ExactSignedRational::new(numerator, scale.denominator as i128)
            }) else {
                continue;
            };
            // Compare reduced slopes instead of multiplying three i128
            // factors. Each difference of two u64 observations fits i128;
            // no failed multiplication can become evidence of equality.
            let valid = paired.iter().all(|(left_value, right_value)| {
                if *right_value == first.1 {
                    *left_value == first.0
                } else {
                    ExactSignedRational::new(*left_value - first.0, *right_value - first.1).as_ref()
                        == Some(&scale)
                }
            });
            if !valid || scale.numerator == 0 {
                continue;
            }
            let mut domain_writer = crate::loomlab::fingerprint::writer("loom.lab.metric-domain");
            for (audit, value) in audits.iter().zip(left_column) {
                if value.is_some() {
                    audit.problem_hash.0.write_canonical(&mut domain_writer);
                }
            }
            result.push(CorpusAffineEquivalence {
                left: *left,
                right: *right,
                scale,
                offset,
                corpus,
                shared_observation_domain: StableObservationDomainHash(domain_writer.finish()),
            });
        }
    }
    result
}

fn heuristic_profiles(audits: &[TspInstanceAudit]) -> Vec<HeuristicProfile> {
    TspDecisionOperator::ALL
        .into_iter()
        .map(|operator| {
            let decisions = audits
                .iter()
                .map(|audit| decision(audit, operator))
                .collect::<Vec<_>>();
            let mut regrets = decisions
                .iter()
                .map(|decision| decision.normalized_regret)
                .collect::<Vec<_>>();
            regrets.sort_by(|left, right| left.cmp_value(*right));
            let aggregate = ExactAggregate::from_regrets(regrets.iter().copied());
            HeuristicProfile {
                operator,
                strict_wins: decisions
                    .iter()
                    .filter(|decision| decision.strict_best)
                    .count(),
                tied_wins: decisions
                    .iter()
                    .filter(|decision| decision.tied_for_best && !decision.strict_best)
                    .count(),
                losses: decisions
                    .iter()
                    .filter(|decision| !decision.tied_for_best)
                    .count(),
                summed_normalized_regret: aggregate.report(false),
                mean_normalized_regret: aggregate.report(true),
                median_regret: regrets[(regrets.len() - 1) / 2],
                maximum_regret: *regrets.last().expect("discovery corpus"),
                deterministic_work: WorkUnits(
                    decisions
                        .iter()
                        .map(|decision| decision.deterministic_work.0)
                        .sum(),
                ),
                allocations: decisions.iter().map(|decision| decision.allocations).sum(),
                two_opt_candidates_examined: decisions
                    .iter()
                    .filter_map(|decision| decision.two_opt.as_ref())
                    .map(|trace| trace.candidate_swaps_examined)
                    .sum(),
                two_opt_swaps_committed: decisions
                    .iter()
                    .filter_map(|decision| decision.two_opt.as_ref())
                    .map(|trace| trace.swaps_committed)
                    .sum(),
            }
        })
        .collect()
}

fn best_fixed_decision(audits: &[TspInstanceAudit]) -> TspDecisionOperator {
    TspDecisionOperator::ALL
        .into_iter()
        .min_by(|left, right| compare_fixed(audits, *left, *right))
        .expect("registered decisions")
}

fn compare_fixed(
    audits: &[TspInstanceAudit],
    left: TspDecisionOperator,
    right: TspDecisionOperator,
) -> Ordering {
    let left_decisions = audits
        .iter()
        .map(|audit| decision(audit, left))
        .collect::<Vec<_>>();
    let right_decisions = audits
        .iter()
        .map(|audit| decision(audit, right))
        .collect::<Vec<_>>();
    let left_sum = ExactAggregate::from_regrets(
        left_decisions
            .iter()
            .map(|decision| decision.normalized_regret),
    );
    let right_sum = ExactAggregate::from_regrets(
        right_decisions
            .iter()
            .map(|decision| decision.normalized_regret),
    );
    left_sum
        .cmp_value(&right_sum)
        .then_with(|| max_regret(&left_decisions).cmp_value(max_regret(&right_decisions)))
        .then_with(|| {
            left_decisions
                .iter()
                .map(|decision| decision.representation_work.0)
                .sum::<u64>()
                .cmp(
                    &right_decisions
                        .iter()
                        .map(|decision| decision.representation_work.0)
                        .sum(),
                )
        })
        .then_with(|| {
            left_decisions
                .iter()
                .map(|decision| decision.metric_work.0)
                .sum::<u64>()
                .cmp(
                    &right_decisions
                        .iter()
                        .map(|decision| decision.metric_work.0)
                        .sum(),
                )
        })
        .then_with(|| {
            left_decisions
                .iter()
                .map(|decision| decision.deterministic_work.0)
                .sum::<u64>()
                .cmp(
                    &right_decisions
                        .iter()
                        .map(|decision| decision.deterministic_work.0)
                        .sum(),
                )
        })
        .then_with(|| {
            left_decisions
                .iter()
                .map(|decision| decision.allocations)
                .sum::<u64>()
                .cmp(
                    &right_decisions
                        .iter()
                        .map(|decision| decision.allocations)
                        .sum(),
                )
        })
        .then_with(|| left.cmp(&right))
}

fn aggregate_for_operator(
    audits: &[TspInstanceAudit],
    operator: TspDecisionOperator,
) -> AggregateDecisionCost {
    aggregate_pairs(
        audits
            .iter()
            .map(|audit| (audit, decision(audit, operator)))
            .collect(),
        false,
    )
}

fn quality_oracle(
    audits: &[TspInstanceAudit],
) -> (AggregateDecisionCost, Vec<TspDecisionOperator>) {
    let decisions = audits
        .iter()
        .map(|audit| {
            audit
                .decisions
                .iter()
                .min_by_key(|decision| {
                    (
                        decision.tour_cost,
                        decision.deterministic_work.0,
                        decision.allocations,
                        decision.operator,
                    )
                })
                .expect("registered decisions")
        })
        .collect::<Vec<_>>();
    let choices = decisions.iter().map(|decision| decision.operator).collect();
    (
        aggregate_pairs(
            audits
                .iter()
                .zip(decisions)
                .map(|(audit, decision)| (audit, decision))
                .collect(),
            false,
        ),
        choices,
    )
}

fn decision_vocabulary_audit(
    audits: &[TspInstanceAudit],
    knowledge: &CuratedTspKnowledgeSource,
    corpus_hash: StableCorpusHash,
    profiles: &[HeuristicProfile],
    best_fixed: TspDecisionOperator,
    best_fixed_cost: &AggregateDecisionCost,
    quality_oracle_cost: &AggregateDecisionCost,
) -> DecisionVocabularyAudit {
    debug_assert_eq!(&aggregate_for_operator(audits, best_fixed), best_fixed_cost);
    let descriptors = decision_operator_descriptors(knowledge);
    let vocabulary_hash = decision_vocabulary_hash(&descriptors);
    let best_fixed_budgeted_decisions = DECISION_VOCABULARY_WORK_BUDGETS
        .into_iter()
        .map(|budget| {
            let decision = TspDecisionOperator::ALL
                .into_iter()
                .filter(|operator| {
                    audits.iter().all(|audit| {
                        let decision = decision(audit, *operator);
                        local_decision_work(decision) <= budget.0
                    })
                })
                .min_by(|left, right| compare_fixed(audits, *left, *right));
            BudgetedDecisionResult {
                max_work_per_instance: budget,
                outcome: decision.map(|operator| aggregate_for_operator(audits, operator)),
                decision,
            }
        })
        .collect();
    let fixed_regret = ExactAggregate::from_regrets(
        audits
            .iter()
            .map(|audit| decision(audit, best_fixed).normalized_regret),
    );
    let budgeted_oracles = DECISION_VOCABULARY_WORK_BUDGETS
        .into_iter()
        .map(|budget| {
            let pairs = audits
                .iter()
                .filter_map(|audit| {
                    audit
                        .decisions
                        .iter()
                        .filter(|decision| local_decision_work(decision) <= budget.0)
                        .min_by_key(|decision| {
                            (
                                decision.tour_cost,
                                local_decision_work(decision),
                                decision.allocations,
                                decision.operator,
                            )
                        })
                        .map(|decision| (audit, decision))
                })
                .collect::<Vec<_>>();
            let selected_regret = ExactAggregate::from_regrets(
                pairs.iter().map(|(_, decision)| decision.normalized_regret),
            );
            BudgetedOracleOutcome {
                max_work_per_instance: budget,
                feasible_instances: pairs.len(),
                improves_over_best_fixed_quality: pairs.len() == audits.len()
                    && selected_regret.cmp_value(&fixed_regret) == Ordering::Less,
                outcome: aggregate_pairs(pairs, false),
            }
        })
        .collect();
    let strict_winner_distribution = profiles
        .iter()
        .map(|profile| DecisionWinProfile {
            decision: profile.operator,
            strict_wins: profile.strict_wins,
            tied_wins: profile.tied_wins,
            losses: profile.losses,
        })
        .collect();
    let mut pairwise_dominance = Vec::new();
    for (left_index, left) in TspDecisionOperator::ALL.iter().enumerate() {
        for right in TspDecisionOperator::ALL.iter().skip(left_index + 1) {
            pairwise_dominance.push(pairwise_dominance_for(audits, *left, *right));
        }
    }
    DecisionVocabularyAudit {
        corpus_hash,
        decision_vocabulary_hash: vocabulary_hash,
        descriptors,
        decision_profiles: profiles.to_vec().into_boxed_slice(),
        best_fixed_quality_decision: best_fixed,
        best_fixed_budgeted_decisions,
        quality_oracle: quality_oracle_cost.clone(),
        budgeted_oracles,
        strict_winner_distribution,
        pairwise_dominance: pairwise_dominance.into_boxed_slice(),
    }
}

fn local_decision_work(decision: &TspDecisionEvaluation) -> u64 {
    decision
        .representation_work
        .0
        .saturating_add(decision.metric_work.0)
        .saturating_add(decision.deterministic_work.0)
}

/// Implements `impl:LAB-TSP-PAIRWISE-DOMINANCE`.
fn pairwise_dominance_for(
    audits: &[TspInstanceAudit],
    left: TspDecisionOperator,
    right: TspDecisionOperator,
) -> PairwiseDecisionDominance {
    let mut profile = PairwiseDecisionDominance {
        left,
        right,
        left_quality_wins: 0,
        right_quality_wins: 0,
        quality_ties: 0,
        left_pareto_dominates: 0,
        right_pareto_dominates: 0,
        incomparable: 0,
    };
    for audit in audits {
        let left_decision = decision(audit, left);
        let right_decision = decision(audit, right);
        match left_decision.tour_cost.cmp(&right_decision.tour_cost) {
            Ordering::Less => profile.left_quality_wins += 1,
            Ordering::Greater => profile.right_quality_wins += 1,
            Ordering::Equal => profile.quality_ties += 1,
        }
        let left_cost = decision_pareto_cost(left_decision);
        let right_cost = decision_pareto_cost(right_decision);
        let left_dominates = coordinatewise_dominates(left_cost, right_cost);
        let right_dominates = coordinatewise_dominates(right_cost, left_cost);
        if left_dominates {
            profile.left_pareto_dominates += 1;
        } else if right_dominates {
            profile.right_pareto_dominates += 1;
        } else {
            profile.incomparable += 1;
        }
    }
    profile
}

fn decision_pareto_cost(decision: &TspDecisionEvaluation) -> [u64; 5] {
    [
        decision.tour_cost,
        decision.representation_work.0,
        decision.metric_work.0,
        decision.deterministic_work.0,
        decision.allocations,
    ]
}

fn coordinatewise_dominates(left: [u64; 5], right: [u64; 5]) -> bool {
    left.iter().zip(right).all(|(left, right)| *left <= right)
        && left.iter().zip(right).any(|(left, right)| *left < right)
}

fn budget_oracle(audits: &[TspInstanceAudit], budget: WorkUnits) -> BudgetConstrainedOracle {
    let pairs = audits
        .iter()
        .filter_map(|audit| {
            let metric_work = audit
                .metric_acquisition
                .iter()
                .map(|report| report.metric_work_charged.0)
                .sum::<u64>();
            audit
                .decisions
                .iter()
                .filter(|decision| {
                    audit
                        .representation_work
                        .0
                        .saturating_add(metric_work)
                        .saturating_add(decision.representation_work.0)
                        .saturating_add(decision.metric_work.0)
                        .saturating_add(decision.deterministic_work.0)
                        <= budget.0
                })
                .min_by_key(|decision| {
                    (
                        decision.tour_cost,
                        decision.deterministic_work.0,
                        decision.allocations,
                        decision.operator,
                    )
                })
                .map(|decision| (audit, decision))
        })
        .collect::<Vec<_>>();
    BudgetConstrainedOracle {
        max_total_work_per_instance: budget,
        feasible_instances: pairs.len(),
        cost: aggregate_pairs(pairs, true),
    }
}

fn aggregate_pairs(
    pairs: Vec<(&TspInstanceAudit, &TspDecisionEvaluation)>,
    charge_acquisition: bool,
) -> AggregateDecisionCost {
    let aggregate =
        ExactAggregate::from_regrets(pairs.iter().map(|(_, decision)| decision.normalized_regret));
    let decisions = pairs
        .iter()
        .map(|(_, decision)| *decision)
        .collect::<Vec<_>>();
    AggregateDecisionCost {
        normalized_regret: aggregate.report(false),
        maximum_regret: max_regret(&decisions),
        representation_work: WorkUnits(
            decisions
                .iter()
                .map(|decision| decision.representation_work.0)
                .sum::<u64>()
                + if charge_acquisition {
                    pairs
                        .iter()
                        .map(|(audit, _)| audit.representation_work.0)
                        .sum()
                } else {
                    0
                },
        ),
        metric_work: WorkUnits(
            decisions
                .iter()
                .map(|decision| decision.metric_work.0)
                .sum::<u64>()
                + if charge_acquisition {
                    pairs
                        .iter()
                        .flat_map(|(audit, _)| &audit.metric_acquisition)
                        .map(|report| report.metric_work_charged.0)
                        .sum()
                } else {
                    0
                },
        ),
        decision_work: WorkUnits(
            decisions
                .iter()
                .map(|decision| decision.deterministic_work.0)
                .sum(),
        ),
        allocations: decisions.iter().map(|decision| decision.allocations).sum(),
        peak_bytes: decisions
            .iter()
            .map(|decision| decision.peak_bytes)
            .max()
            .unwrap_or(0),
    }
}

fn max_regret(decisions: &[&TspDecisionEvaluation]) -> ExactRegret {
    decisions
        .iter()
        .map(|decision| decision.normalized_regret)
        .max_by(|left, right| left.cmp_value(*right))
        .expect("nonempty decision set")
}

fn gain_against_fixed(
    audits: &[TspInstanceAudit],
    fixed: &AggregateDecisionCost,
    selected: AggregateDecisionCost,
    choices: &[TspDecisionOperator],
    fixed_operator: TspDecisionOperator,
) -> AggregateDecisionGain {
    let fixed_exact = ExactAggregate::from_regrets(
        audits
            .iter()
            .map(|audit| decision(audit, fixed_operator).normalized_regret),
    );
    let selected_exact = ExactAggregate::from_regrets(
        audits
            .iter()
            .zip(choices)
            .map(|(audit, choice)| decision(audit, *choice).normalized_regret),
    );
    AggregateDecisionGain {
        fixed_cost: fixed.clone(),
        selected_cost: selected,
        instances_strictly_improved: audits
            .iter()
            .zip(choices)
            .filter(|(audit, choice)| {
                decision(audit, **choice).tour_cost < decision(audit, fixed_operator).tour_cost
            })
            .count(),
        strictly_better: selected_exact.cmp_value(&fixed_exact) == Ordering::Less,
    }
}

fn selector_headroom_cases(
    audits: &[TspInstanceAudit],
    fixed_operator: TspDecisionOperator,
    oracle_choices: &[TspDecisionOperator],
) -> Vec<SelectorHeadroomCase> {
    let mut cases = audits
        .iter()
        .zip(oracle_choices)
        .filter_map(|(audit, oracle_operator)| {
            let fixed = decision(audit, fixed_operator);
            let oracle = decision(audit, *oracle_operator);
            (oracle.tour_cost < fixed.tour_cost).then(|| SelectorHeadroomCase {
                problem: audit.problem_hash,
                research_family: audit.research_family,
                research_generator_parameters: audit.research_generator_parameters.clone(),
                city_count: audit.city_count,
                ordinal: audit.ordinal,
                fixed_decision: fixed_operator,
                fixed_cost: fixed.tour_cost,
                oracle_decision: *oracle_operator,
                oracle_cost: oracle.tour_cost,
                absolute_gain: fixed.tour_cost - oracle.tour_cost,
                exact_relative_gain: ExactRatio::new(
                    fixed.tour_cost - oracle.tour_cost,
                    fixed.tour_cost,
                )
                .expect("positive fixed tour cost"),
                admitted_representations: audit.admitted_schema_fingerprints.clone(),
                deployable_metrics: audit.metric_values.clone(),
                decision_traces: audit
                    .decisions
                    .iter()
                    .map(|decision| SelectorDecisionTrace {
                        operator: decision.operator,
                        tour_cost: decision.tour_cost,
                        deterministic_work: decision.deterministic_work,
                        representation_work: decision.representation_work,
                        metric_work: decision.metric_work,
                        allocations: decision.allocations,
                        construction_trace: decision.construction_trace.clone(),
                        two_opt: decision.two_opt.clone(),
                    })
                    .collect(),
            })
        })
        .collect::<Vec<_>>();
    cases.sort_unstable_by_key(|case| case.problem);
    cases
}

fn selector_exception_pattern(cases: &[SelectorHeadroomCase]) -> SelectorExceptionPattern {
    let common_winner = cases.first().and_then(|first| {
        cases
            .iter()
            .all(|case| case.oracle_decision == first.oracle_decision)
            .then_some(first.oracle_decision)
    });
    let common_family = cases.first().and_then(|first| {
        cases
            .iter()
            .all(|case| case.research_family == first.research_family)
            .then_some(first.research_family)
    });
    let common_size = cases.first().and_then(|first| {
        cases
            .iter()
            .all(|case| case.city_count == first.city_count)
            .then_some(first.city_count)
    });
    let ranges = MetricKey::DEPLOYABLE
        .into_iter()
        .map(|metric| {
            let values = cases
                .iter()
                .filter_map(|case| {
                    case.deployable_metrics
                        .iter()
                        .find(|value| value.metric == metric)
                        .map(|value| value.value)
                })
                .collect::<Vec<_>>();
            SelectorMetricRange {
                metric,
                minimum: values.iter().copied().min(),
                maximum: values.iter().copied().max(),
                observed_cases: values.len(),
            }
        })
        .collect();
    SelectorExceptionPattern {
        one_alternative_wins_every_case: common_winner,
        one_family_contains_every_case: common_family,
        one_city_count_contains_every_case: common_size,
        deployable_metric_ranges: ranges,
        all_gains_are_one_unit: cases.iter().all(|case| case.absolute_gain == 1),
    }
}

fn selector_headroom_detail(
    cases: &[SelectorHeadroomCase],
    fixed_quality_outcome: AggregateDecisionCost,
    oracle_quality_outcome: AggregateDecisionCost,
) -> SelectorHeadroom {
    let mut gains = cases
        .iter()
        .map(|case| case.exact_relative_gain)
        .collect::<Vec<_>>();
    gains.sort_by(|left, right| left.cmp_value(*right));
    let aggregate = ExactAggregate::from_ratios(gains.iter().copied()).report(false);
    SelectorHeadroom {
        strict_improvement_instances: cases.len(),
        total_absolute_gain: cases
            .iter()
            .map(|case| u128::from(case.absolute_gain))
            .sum(),
        total_exact_relative_gain: aggregate,
        maximum_instance_gain: gains.last().copied().unwrap_or(ExactRatio {
            numerator: 0,
            denominator: 1,
        }),
        median_positive_gain: (!gains.is_empty()).then(|| gains[(gains.len() - 1) / 2]),
        fixed_quality_outcome,
        oracle_quality_outcome,
    }
}

fn fixed_decision_dominance(
    audits: &[TspInstanceAudit],
    profiles: &[HeuristicProfile],
    fixed_operator: TspDecisionOperator,
) -> FixedDecisionDominanceAudit {
    let profile = profiles
        .iter()
        .find(|profile| profile.operator == fixed_operator)
        .expect("fixed profile");
    let base_operator = match fixed_operator {
        TspDecisionOperator::NearestNeighborThenTwoOpt => TspDecisionOperator::NearestNeighbor,
        TspDecisionOperator::CheapestInsertionThenTwoOpt => TspDecisionOperator::CheapestInsertion,
        TspDecisionOperator::FarthestInsertionThenTwoOpt => TspDecisionOperator::FarthestInsertion,
        TspDecisionOperator::MultiStartNearestNeighborThenTwoOpt => {
            TspDecisionOperator::MultiStartNearestNeighbor
        }
        TspDecisionOperator::MstPreorderDoubleTreeThenTwoOpt => {
            TspDecisionOperator::MstPreorderDoubleTree
        }
        TspDecisionOperator::MultiFragmentShortestLinkThenTwoOpt => {
            TspDecisionOperator::MultiFragmentShortestLink
        }
        operator => operator,
    };
    let commits = audits
        .iter()
        .filter_map(|audit| decision(audit, fixed_operator).two_opt.as_ref())
        .map(|trace| trace.swaps_committed)
        .sum::<u64>();
    let families_where_never_loses = TspInstanceFamily::ALL
        .into_iter()
        .filter(|family| {
            audits
                .iter()
                .filter(|audit| audit.research_family == *family)
                .all(|audit| decision(audit, fixed_operator).tied_for_best)
        })
        .collect();
    FixedDecisionDominanceAudit {
        decision: fixed_operator,
        unique_wins: profile.strict_wins,
        tied_wins: profile.tied_wins,
        losses: profile.losses,
        base_tours_improved_by_two_opt: audits
            .iter()
            .filter(|audit| {
                decision(audit, fixed_operator).tour_cost < decision(audit, base_operator).tour_cost
            })
            .count(),
        average_committed_two_opt_moves: ExactRatio::new(commits, audits.len() as u64)
            .expect("nonempty corpus"),
        worst_regret: profile.maximum_regret,
        families_where_never_loses,
    }
}

fn representation_partition_signals(
    audits: &[TspInstanceAudit],
    knowledge: &CuratedTspKnowledgeSource,
    fixed_operator: TspDecisionOperator,
    fixed_cost: &AggregateDecisionCost,
) -> Vec<PartitionSignal> {
    let point_schema = knowledge.schema_fingerprint(knowledge.schemas.rectilinear_points);
    let (left, right): (Vec<_>, Vec<_>) = audits
        .iter()
        .partition(|audit| audit.admitted_schema_fingerprints.contains(&point_schema));
    if left.is_empty() || right.is_empty() {
        return Vec::new();
    }
    let left_best = best_fixed_decision_refs(&left);
    let right_best = best_fixed_decision_refs(&right);
    if left_best == right_best {
        return Vec::new();
    }
    let choices = audits
        .iter()
        .map(|audit| {
            if audit.admitted_schema_fingerprints.contains(&point_schema) {
                left_best
            } else {
                right_best
            }
        })
        .collect::<Vec<_>>();
    let mut selected = aggregate_pairs(
        audits
            .iter()
            .zip(&choices)
            .map(|(audit, operator)| (audit, decision(audit, *operator)))
            .collect(),
        false,
    );
    selected.representation_work = WorkUnits(audits.len() as u64);
    let left_city_sizes = left
        .iter()
        .map(|audit| audit.city_count)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let right_city_sizes = right
        .iter()
        .map(|audit| audit.city_count)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    vec![PartitionSignal {
        predicate: ReadinessPredicate::HasRepresentation {
            schema: point_schema,
            acquisition_work: WorkUnits(1),
        },
        left_support: left.len(),
        right_support: right.len(),
        left_city_sizes,
        right_city_sizes,
        left_best_decision: left_best,
        right_best_decision: right_best,
        improvement_over_fixed: gain_against_fixed(
            audits,
            fixed_cost,
            selected,
            &choices,
            fixed_operator,
        ),
    }]
}

fn best_fixed_decision_refs(audits: &[&TspInstanceAudit]) -> TspDecisionOperator {
    TspDecisionOperator::ALL
        .into_iter()
        .min_by(|left, right| {
            let left_decisions = audits
                .iter()
                .map(|audit| decision(audit, *left))
                .collect::<Vec<_>>();
            let right_decisions = audits
                .iter()
                .map(|audit| decision(audit, *right))
                .collect::<Vec<_>>();
            ExactAggregate::from_regrets(
                left_decisions
                    .iter()
                    .map(|decision| decision.normalized_regret),
            )
            .cmp_value(&ExactAggregate::from_regrets(
                right_decisions
                    .iter()
                    .map(|decision| decision.normalized_regret),
            ))
            .then_with(|| left.cmp(right))
        })
        .expect("registered decisions")
}

fn decision(audit: &TspInstanceAudit, operator: TspDecisionOperator) -> &TspDecisionEvaluation {
    audit
        .decisions
        .iter()
        .find(|decision| decision.operator == operator)
        .expect("complete paired experiment")
}

fn gcd_u128(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::tsp::{DeterministicTspInstance, run_heuristic, tour_cost};

    #[test]
    fn exact_regret_comparison_uses_rational_cross_products() {
        let left = ExactRegret::new(11, 10).unwrap();
        let right = ExactRegret::new(102, 100).unwrap();
        assert_eq!(left.cmp_value(right), Ordering::Greater);
    }

    #[test]
    fn raw_tour_cost_aggregation_is_not_the_fixed_baseline_objective() {
        let raw_left = 2_u64 + 1_000;
        let raw_right = 1_u64 + 1_100;
        assert!(raw_left < raw_right);
        let normalized_left = ExactAggregate::from_regrets([
            ExactRegret::new(2, 1).unwrap(),
            ExactRegret::new(1_000, 1_000).unwrap(),
        ]);
        let normalized_right = ExactAggregate::from_regrets([
            ExactRegret::new(1, 1).unwrap(),
            ExactRegret::new(1_100, 1_000).unwrap(),
        ]);
        assert_eq!(normalized_right.cmp_value(&normalized_left), Ordering::Less);
    }

    #[test]
    fn strict_two_opt_contract_holds_for_every_refined_reference_operator() {
        for family in TspInstanceFamily::ALL {
            let instance = DeterministicTspInstance::for_family(family, 77, 8);
            for operator in [
                TspDecisionOperator::NearestNeighborThenTwoOpt,
                TspDecisionOperator::CheapestInsertionThenTwoOpt,
                TspDecisionOperator::FarthestInsertionThenTwoOpt,
            ] {
                let result = run_heuristic(&instance.matrix, operator).unwrap();
                let trace = result.two_opt_trace.as_ref().unwrap();
                assert!(trace.final_cost <= trace.initial_cost);
                assert_eq!(
                    trace.final_cost == trace.initial_cost,
                    trace.swaps_committed == 0
                );
                assert_eq!(
                    tour_cost(&instance.matrix, &result.tour).unwrap(),
                    result.cost
                );
            }
        }
    }

    #[test]
    fn smoke_readiness_report_is_deterministic_and_keeps_oracles_out_of_metrics() {
        let config = TspCorpusConfig::ci_smoke();
        let first = build_policy_induction_readiness_report(&config).unwrap();
        let second = build_policy_induction_readiness_report(&config).unwrap();
        assert_eq!(first.semantic_hash, second.semantic_hash);
        assert_eq!(first, second);
        assert!(
            first
                .metric_profiles
                .iter()
                .all(|profile| profile.availability.deployable())
        );
        assert!(
            first
                .instance_audits
                .iter()
                .filter(|audit| !matches!(
                    audit.research_family,
                    TspInstanceFamily::Rectilinear | TspInstanceFamily::ClusteredRectilinear
                ))
                .all(|audit| !audit
                    .metric_values
                    .iter()
                    .any(|value| { value.metric == MetricKey::RectilinearClusterSeparation }))
        );
    }

    #[test]
    fn research_headroom_report_names_the_three_known_oracle_exceptions_exactly() {
        let report =
            build_policy_induction_readiness_report(&TspCorpusConfig::research_baseline()).unwrap();
        let legacy_fixed = TspDecisionOperator::LEGACY
            .into_iter()
            .min_by(|left, right| compare_fixed(&report.instance_audits, *left, *right))
            .unwrap();
        let legacy_choices = report
            .instance_audits
            .iter()
            .map(|audit| {
                TspDecisionOperator::LEGACY
                    .into_iter()
                    .min_by_key(|operator| {
                        let decision = decision(audit, *operator);
                        (
                            decision.tour_cost,
                            decision.deterministic_work.0,
                            decision.allocations,
                            decision.operator,
                        )
                    })
                    .unwrap()
            })
            .collect::<Vec<_>>();
        let legacy_cases =
            selector_headroom_cases(&report.instance_audits, legacy_fixed, &legacy_choices);
        let expected = BTreeSet::from([
            StableProblemHash(crate::loomlab::fingerprint::StableFingerprint([
                6382377562687983542,
                8123467792431848447,
                9966239872487696988,
                6954518474167072816,
            ])),
            StableProblemHash(crate::loomlab::fingerprint::StableFingerprint([
                899304873620792632,
                12607898645360977289,
                17835998226820576242,
                5135315014559408454,
            ])),
            StableProblemHash(crate::loomlab::fingerprint::StableFingerprint([
                3857477819306385974,
                15424741417863004757,
                8689536361563366908,
                12675625644732961660,
            ])),
        ]);
        assert_eq!(
            legacy_cases
                .iter()
                .map(|case| case.problem)
                .collect::<BTreeSet<_>>(),
            expected
        );
        assert!(
            legacy_cases
                .windows(2)
                .all(|pair| pair[0].problem < pair[1].problem)
        );
        let pattern = selector_exception_pattern(&legacy_cases);
        let detail = selector_headroom_detail(
            &legacy_cases,
            aggregate_for_operator(&report.instance_audits, legacy_fixed),
            aggregate_pairs(
                report
                    .instance_audits
                    .iter()
                    .zip(&legacy_choices)
                    .map(|(audit, operator)| (audit, decision(audit, *operator)))
                    .collect(),
                false,
            ),
        );
        assert_eq!(detail.total_absolute_gain, 60);
        assert_eq!(
            detail.maximum_instance_gain,
            ExactRatio::new(2, 27).unwrap()
        );
        assert_eq!(
            detail.median_positive_gain,
            Some(ExactRatio::new(17, 458).unwrap())
        );
        assert_eq!(pattern.one_alternative_wins_every_case, None);
        assert_eq!(pattern.one_family_contains_every_case, None);
        assert_eq!(pattern.one_city_count_contains_every_case, None);
        assert!(legacy_cases.iter().all(|case| {
            let snapshot = serde_json::to_string(&case.deployable_metrics).unwrap();
            !snapshot.contains("research_family")
                && !snapshot.contains("generator")
                && case.absolute_gain == case.fixed_cost - case.oracle_cost
        }));
    }

    #[test]
    fn exact_affine_analysis_requires_identical_missingness() {
        let columns = BTreeMap::from([
            (MetricKey::CityCount, vec![Some(1), Some(2), None]),
            (
                MetricKey::MinimumEdgeWeight,
                vec![Some(3), Some(5), Some(7)],
            ),
        ]);
        let audits = Vec::new();
        assert!(
            affine_equivalences(
                &columns,
                StableCorpusHash(semantic_identity("test.corpus", "c")),
                &audits
            )
            .is_empty()
        );
    }

    #[test]
    fn grounded_decision_vocabulary_is_valid_and_preserves_the_v1_corpus() {
        let report =
            build_policy_induction_readiness_report(&TspCorpusConfig::research_baseline()).unwrap();
        assert_eq!(
            report.discovery_corpus.corpus_hash,
            StableCorpusHash(crate::loomlab::fingerprint::StableFingerprint([
                8724215654848597912,
                833637634367794085,
                4908644898710558522,
                1215132504986765710,
            ]))
        );
        assert_eq!(
            report.decision_vocabulary_audit.descriptors.len(),
            TspDecisionOperator::ALL.len()
        );
        assert_eq!(
            report.decision_vocabulary_audit.pairwise_dominance.len(),
            TspDecisionOperator::ALL.len() * (TspDecisionOperator::ALL.len() - 1) / 2
        );
        for pair in &report.decision_vocabulary_audit.pairwise_dominance {
            assert_eq!(
                pair.left_quality_wins + pair.right_quality_wins + pair.quality_ties,
                100
            );
            assert_eq!(
                pair.left_pareto_dominates + pair.right_pareto_dominates + pair.incomparable,
                100
            );
        }
        for audit in &report.instance_audits {
            assert_eq!(audit.decisions.len(), TspDecisionOperator::ALL.len());
            for decision in &audit.decisions {
                if matches!(
                    decision.operator,
                    TspDecisionOperator::MstPreorderDoubleTree
                        | TspDecisionOperator::MstPreorderDoubleTreeThenTwoOpt
                ) {
                    assert!(decision.tour_cost <= decision.optimal_cost * 2);
                    assert_eq!(decision.representation_work, WorkUnits(1));
                }
                match &decision.construction_trace {
                    DecisionConstructionTrace::MultiStartNearestNeighbor(trace) => {
                        assert_eq!(usize::from(trace.starts_evaluated), audit.city_count);
                        assert_eq!(trace.trials.len(), audit.city_count);
                    }
                    DecisionConstructionTrace::MultiFragmentShortestLink(trace) => {
                        assert_eq!(trace.accepted_edges.len(), audit.city_count);
                    }
                    _ => {}
                }
            }
        }
        for operator in TspDecisionOperator::LEGACY {
            let profile = report
                .heuristic_profiles
                .iter()
                .find(|profile| profile.operator == operator)
                .unwrap();
            let expected_work = match operator {
                TspDecisionOperator::NearestNeighbor => 2_900,
                TspDecisionOperator::CheapestInsertion => 15_190,
                TspDecisionOperator::FarthestInsertion => 12_000,
                TspDecisionOperator::NearestNeighborThenTwoOpt => 6_274,
                TspDecisionOperator::CheapestInsertionThenTwoOpt => 17_587,
                TspDecisionOperator::FarthestInsertionThenTwoOpt => 14_303,
                _ => unreachable!(),
            };
            assert_eq!(profile.deterministic_work, WorkUnits(expected_work));
        }
    }

    #[test]
    fn structural_extremes_v2_readiness_is_deterministic_and_blocks_induction() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let first = build_policy_induction_readiness_report(&config).unwrap();
        let second = build_policy_induction_readiness_report(&config).unwrap();
        assert_eq!(first.semantic_hash, second.semantic_hash);
        assert_eq!(first.discovery_corpus, second.discovery_corpus);
        assert_eq!(first.instance_audits, second.instance_audits);
        assert_eq!(first.discovery_corpus.schema_version, 2);
        assert_eq!(first.discovery_corpus.instance_count, 200);
        assert_eq!(
            first.selector_headroom_detail.strict_improvement_instances,
            9
        );
        assert_eq!(first.selector_headroom_detail.total_absolute_gain, 190);
        assert_eq!(
            first.readiness,
            PolicyInductionReadiness::NotReady {
                reasons: vec![ReadinessFailure::InsufficientRepeatedDecisionHeterogeneity]
                    .into_boxed_slice(),
            }
        );
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;

    #[test]
    fn affine_equivalence_rejects_double_checked_overflow() {
        let t = 10_000_000_000_000_u64;
        let corpus = StableCorpusHash(semantic_identity("test.corpus", "l0033-f01"));
        let mut columns = BTreeMap::from([
            (
                MetricKey::MinimumEdgeWeight,
                vec![Some(1), Some(t), Some(t)],
            ),
            (
                MetricKey::MaximumEdgeWeight,
                vec![Some(1), Some(t + 1), Some(t)],
            ),
        ]);
        // The first two rows fix a slope (t-1)/t. Equal right values must
        // have equal left values; the third row breaks that affine relation.
        assert!(affine_equivalences(&columns, corpus, &[]).is_empty());

        columns.get_mut(&MetricKey::MaximumEdgeWeight).unwrap()[2] = Some(t + 1);
        let equivalent = affine_equivalences(&columns, corpus, &[]);
        assert_eq!(equivalent.len(), 1);
        assert_eq!(
            equivalent[0].scale,
            ExactSignedRational::new(i128::from(t - 1), i128::from(t)).unwrap()
        );
        assert_eq!(
            equivalent[0].offset,
            ExactSignedRational::new(1, i128::from(t)).unwrap()
        );
        assert_eq!(equivalent[0].corpus, corpus);

        columns.insert(
            MetricKey::MinimumEdgeWeight,
            vec![Some(9), Some(5), Some(1)],
        );
        columns.insert(
            MetricKey::MaximumEdgeWeight,
            vec![Some(1), Some(2), Some(3)],
        );
        assert_eq!(
            affine_equivalences(&columns, corpus, &[])[0].scale,
            ExactSignedRational::new(-4, 1).unwrap()
        );
        columns.get_mut(&MetricKey::MaximumEdgeWeight).unwrap()[1] = None;
        assert!(affine_equivalences(&columns, corpus, &[]).is_empty());
    }
}
