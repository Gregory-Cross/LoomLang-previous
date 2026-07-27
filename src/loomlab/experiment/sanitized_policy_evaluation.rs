use crate::loomlab::atomic_metric::{
    AvailableRepresentationBundle, DecisionTrace, ExecutionWork, ExecutorBudget, ExecutorConfig,
    ExecutorOutcome, SanitizedDecisionPolicy, SanitizedPolicyDecisionRecord, SanitizedPolicyRanker,
    SearchMode, TspExecutorInstance, execute_single_trajectory, replay_decision_trace,
    sanitized_policies,
};
use crate::loomlab::experiment::{
    DiscoveryFoldManifest, DynamicExactRegretAggregate, EnumeratedOptimalCompletionEvaluator,
    FoldId, NullBaselineDifferential, OptimalCompletionEvaluator, build_discovery_fold_manifest,
};
use crate::loomlab::fingerprint::{
    StableAggregateResultHash, StableFoldResultHash, StablePolicyFingerprint, StableProblemHash,
    semantic_identity, writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{CorpusPartition, CorpusProfile, TspCorpusConfig, load_for_induction};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ExactCountRatio {
    pub numerator: u64,
    pub denominator: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyRunResult {
    pub problem: StableProblemHash,
    pub fold: FoldId,
    pub completed: bool,
    pub budget_exhausted: bool,
    pub dead_end: bool,
    pub optimal: bool,
    pub tour_cost: Option<u64>,
    pub optimal_cost: u64,
    pub regret: Option<ExactRegret>,
    pub work: ExecutionWork,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub secondary_activations: u64,
    pub secondary_action_changes: u64,
    pub total_top_tier_members: u64,
    pub decision_count: u64,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub counterfactual_null: NullBaselineDifferential,
    pub trace_hash: crate::loomlab::fingerprint::StableDecisionTraceFingerprint,
    pub policy_bundle_hash: StableFoldResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedFoldEvaluation {
    pub fold: FoldId,
    pub instance_count: u32,
    pub exact_completions: u32,
    pub completed: u32,
    pub budget_exhausted: u32,
    pub dead_ends: u32,
    pub invariant_failures: u32,
    pub summed_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub secondary_activations: u64,
    pub secondary_action_changes: u64,
    pub average_top_tier_size: ExactCountRatio,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub counterfactual_null: NullBaselineDifferential,
    pub run_hashes: Box<[StableFoldResultHash]>,
    pub result_hash: StableFoldResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyAggregate {
    pub exact_completions: u32,
    pub completed: u32,
    pub budget_exhausted: u32,
    pub dead_ends: u32,
    pub invariant_failures: u32,
    pub summed_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub secondary_activations: u64,
    pub secondary_action_changes: u64,
    pub average_top_tier_size: ExactCountRatio,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub counterfactual_null: NullBaselineDifferential,
    pub aggregate_hash: StableAggregateResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyEvaluation {
    pub policy: SanitizedDecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub per_fold: [SanitizedFoldEvaluation; 4],
    pub aggregate: SanitizedPolicyAggregate,
    pub runs: Box<[SanitizedPolicyRunResult]>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SanitizedPolicyEvaluationError {
    #[error("B3r may load only the structural-v2 discovery corpus")]
    Corpus,
    #[error("sanitized policy or grammar identity is invalid")]
    Policy,
    #[error("sanitized policy execution or trace replay failed")]
    Execution,
    #[error("offline exact evaluation failed")]
    Oracle,
    #[error("sanitized policy result arithmetic overflowed")]
    Overflow,
}

#[derive(Default)]
struct Accumulator {
    runs: Vec<SanitizedPolicyRunResult>,
}

/// Discovery-only B3r evaluation. The executor receives an empty
/// representation bundle; every derived artifact is acquired by the
/// policy-local session after deterministic reservation.
pub fn evaluate_sanitized_policies(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
) -> Result<(DiscoveryFoldManifest, Box<[SanitizedPolicyEvaluation]>), SanitizedPolicyEvaluationError>
{
    if config.profile != CorpusProfile::StructuralExtremesV2 {
        return Err(SanitizedPolicyEvaluationError::Corpus);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| SanitizedPolicyEvaluationError::Corpus)?;
    let manifest = build_discovery_fold_manifest(config)
        .map_err(|_| SanitizedPolicyEvaluationError::Corpus)?;
    let mut accumulators = policies
        .iter()
        .map(|policy| {
            policy
                .validate()
                .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
            Ok((
                policy
                    .fingerprint()
                    .map_err(|_| SanitizedPolicyEvaluationError::Policy)?,
                Accumulator::default(),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, SanitizedPolicyEvaluationError>>()?;
    if accumulators.len() != policies.len() {
        return Err(SanitizedPolicyEvaluationError::Policy);
    }

    for corpus_instance in corpus.instances.iter() {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
        let fold = manifest
            .fold_for(corpus_instance.problem_hash)
            .ok_or(SanitizedPolicyEvaluationError::Corpus)?;
        // The oracle is evaluator-only. It is never stored in the policy
        // acquisition context or the executor representation bundle.
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance)
            .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?;
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(policies.len().max(1));
        let chunk_size = policies.len().div_ceil(workers);
        let batch = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in policies.chunks(chunk_size) {
                let evaluator = &evaluator;
                let instance = &instance;
                handles.push(scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|policy| {
                            let fingerprint = policy
                                .fingerprint()
                                .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
                            evaluate_run(
                                corpus_instance.problem_hash,
                                fold,
                                instance,
                                evaluator,
                                policy,
                                budget,
                            )
                            .map(|run| (fingerprint, run))
                        })
                        .collect::<Result<Vec<_>, SanitizedPolicyEvaluationError>>()
                }));
            }
            let mut batch = Vec::with_capacity(policies.len());
            for handle in handles {
                batch.extend(
                    handle
                        .join()
                        .map_err(|_| SanitizedPolicyEvaluationError::Execution)??,
                );
            }
            Ok::<_, SanitizedPolicyEvaluationError>(batch)
        })?;
        for (fingerprint, run) in batch {
            accumulators
                .get_mut(&fingerprint)
                .ok_or(SanitizedPolicyEvaluationError::Policy)?
                .runs
                .push(run);
        }
    }

    let mut evaluations = policies
        .iter()
        .map(|policy| {
            let fingerprint = policy
                .fingerprint()
                .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
            aggregate_policy(
                policy.clone(),
                fingerprint,
                accumulators
                    .remove(&fingerprint)
                    .ok_or(SanitizedPolicyEvaluationError::Policy)?
                    .runs,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    evaluations.sort_unstable_by_key(|evaluation| evaluation.policy_fingerprint);
    Ok((manifest, evaluations.into_boxed_slice()))
}

pub fn evaluate_complete_sanitized_grammar(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<(DiscoveryFoldManifest, Box<[SanitizedPolicyEvaluation]>), SanitizedPolicyEvaluationError>
{
    evaluate_sanitized_policies(config, budget, &sanitized_policies())
}

fn evaluate_run(
    problem: StableProblemHash,
    fold: FoldId,
    instance: &TspExecutorInstance,
    evaluator: &impl OptimalCompletionEvaluator,
    policy: &SanitizedDecisionPolicy,
    budget: ExecutorBudget,
) -> Result<SanitizedPolicyRunResult, SanitizedPolicyEvaluationError> {
    let ranker = SanitizedPolicyRanker::new(policy.clone(), problem, 0)
        .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
    let outcome = execute_single_trajectory(
        instance,
        &AvailableRepresentationBundle::default(),
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget,
        },
    );
    let session = ranker.identity();
    if session.problem != problem
        || session.initial_cache_mode
            != crate::loomlab::atomic_metric::PolicyEvaluationCacheMode::Cold
    {
        return Err(SanitizedPolicyEvaluationError::Execution);
    }
    let records = ranker.take_records();
    let (completed, tour_cost, trace, work, budget_exhausted, dead_end) = match outcome {
        ExecutorOutcome::Completed { tour, trace, work } => {
            (true, Some(tour.cost), trace, work, false, false)
        }
        ExecutorOutcome::BudgetExhausted { trace, work, .. } => {
            (false, None, trace, work, true, false)
        }
        ExecutorOutcome::DeadEnd { trace, work, .. } => (false, None, trace, work, false, true),
        ExecutorOutcome::InvariantViolation { .. } | ExecutorOutcome::EmergencyTimeout { .. } => {
            return Err(SanitizedPolicyEvaluationError::Execution);
        }
    };
    validate_records(instance, &trace, &records)?;
    replay_decision_trace(instance, &trace)
        .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    let optimal_cost = evaluator
        .global_optimum_cost(instance)
        .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?;
    let null = audit_null(instance, &trace, evaluator)?;
    let regret = tour_cost.and_then(|cost| ExactRegret::new(cost, optimal_cost));
    let secondary_activations = records
        .iter()
        .filter(|record| record.secondary.is_some())
        .count() as u64;
    let secondary_action_changes = records
        .iter()
        .filter(|record| {
            record.secondary.is_some()
                && record
                    .selection_preorder
                    .primary_tiers
                    .first()
                    .and_then(|tier| tier.first())
                    != record.selection_preorder.selected_top_tier.first()
        })
        .count() as u64;
    let policy_bundle_hash = run_hash(policy, problem, &trace, &records, session.cache_namespace)?;
    Ok(SanitizedPolicyRunResult {
        problem,
        fold,
        completed,
        budget_exhausted,
        dead_end,
        optimal: tour_cost == Some(optimal_cost),
        tour_cost,
        optimal_cost,
        regret,
        work,
        cache_hits: records
            .iter()
            .map(|record| u64::from(record.cache_hits))
            .sum(),
        cache_misses: records
            .iter()
            .map(|record| u64::from(record.cache_misses))
            .sum(),
        secondary_activations,
        secondary_action_changes,
        total_top_tier_members: trace.tie_telemetry.total_top_tier_members,
        decision_count: trace.tie_telemetry.decision_count,
        maximum_top_tier_size: u16::try_from(trace.tie_telemetry.maximum_top_tier_size)
            .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
        tie_break_reliance: trace.tie_telemetry.tie_break_reliance_count,
        counterfactual_null: null,
        trace_hash: trace.fingerprint,
        policy_bundle_hash,
    })
}

fn validate_records(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    records: &[SanitizedPolicyDecisionRecord],
) -> Result<(), SanitizedPolicyEvaluationError> {
    if records.len() != trace.entries.len() {
        return Err(SanitizedPolicyEvaluationError::Execution);
    }
    let mut state = crate::loomlab::atomic_metric::PartialTourState::initial(instance);
    for (entry, record) in trace.entries.iter().zip(records) {
        let secondary = record.secondary.as_ref();
        let expected = DecisionQuoteParts {
            measurements: if record.primary_bundle.is_none() {
                0
            } else {
                u64::try_from(
                    record
                        .selection_preorder
                        .primary_tiers
                        .iter()
                        .flatten()
                        .count(),
                )
                .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?
                    + secondary.map_or(0, |_| {
                        record
                            .selection_preorder
                            .primary_tiers
                            .first()
                            .map_or(0, |tier| tier.len()) as u64
                    })
            },
            metric_work: record.primary.total_work.0
                + secondary.map_or(0, |quote| quote.total_work.0),
        };
        if record.state != state.semantic_fingerprint
            || entry.state_fingerprint != state.stable_fingerprint
            || entry.quote.metric_work.0 != expected.metric_work
            || entry.quote.admissible_action_measurements != expected.measurements
            || record.primary.total_work.0
                != record.primary.fingerprint_computation_work.0
                    + record.primary.cache_lookup_work.0
                    + record.primary.artifact_validation_work.0
                    + record.primary.missing_representation_work.0
                    + record.primary.observation_work.0
            || secondary.is_some_and(|quote| {
                quote.total_work.0
                    != quote.fingerprint_computation_work.0
                        + quote.cache_lookup_work.0
                        + quote.artifact_validation_work.0
                        + quote.missing_representation_work.0
                        + quote.observation_work.0
            })
        {
            return Err(SanitizedPolicyEvaluationError::Execution);
        }
        let actions = crate::loomlab::atomic_metric::admissible_actions(instance, &state)
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
        let selected = actions
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(SanitizedPolicyEvaluationError::Execution)?;
        state = crate::loomlab::atomic_metric::apply_transition(instance, state, selected)
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?
            .0;
    }
    let replay = replay_decision_trace(instance, trace)
        .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    if trace.entries.last().is_some() && replay.final_state.instance != instance.stable_fingerprint
    {
        return Err(SanitizedPolicyEvaluationError::Execution);
    }
    Ok(())
}

struct DecisionQuoteParts {
    measurements: u64,
    metric_work: u64,
}

fn audit_null(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    evaluator: &impl OptimalCompletionEvaluator,
) -> Result<NullBaselineDifferential, SanitizedPolicyEvaluationError> {
    let mut state = crate::loomlab::atomic_metric::PartialTourState::initial(instance);
    let mut result = NullBaselineDifferential::default();
    for entry in trace.entries.iter() {
        if evaluator
            .count_surviving_optima(instance, &state)
            .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?
            .unwrap_or(0)
            > 0
        {
            let selected = evaluator
                .classify_action(instance, &state, entry.selected_action)
                .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?
                .preserves_an_optimum();
            let null_action = entry
                .action_preorder
                .tiers
                .iter()
                .flatten()
                .map(|action| action.edge)
                .min()
                .ok_or(SanitizedPolicyEvaluationError::Execution)?;
            let null = evaluator
                .classify_action(instance, &state, null_action)
                .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?
                .preserves_an_optimum();
            match (selected, null) {
                (true, false) => result.metric_only_preserves += 1,
                (false, true) => result.null_only_preserves += 1,
                (true, true) => result.both_preserve += 1,
                (false, false) => result.neither_preserves += 1,
            }
            result.decisions_changed_from_null += u64::from(entry.selected_action != null_action);
        }
        let actions = crate::loomlab::atomic_metric::admissible_actions(instance, &state)
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
        let action = actions
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(SanitizedPolicyEvaluationError::Execution)?;
        state = crate::loomlab::atomic_metric::apply_transition(instance, state, action)
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?
            .0;
    }
    Ok(result)
}

fn aggregate_policy(
    policy: SanitizedDecisionPolicy,
    policy_fingerprint: StablePolicyFingerprint,
    mut runs: Vec<SanitizedPolicyRunResult>,
) -> Result<SanitizedPolicyEvaluation, SanitizedPolicyEvaluationError> {
    runs.sort_unstable_by_key(|run| (run.fold, run.problem));
    let folds = (0..4)
        .map(|fold| {
            aggregate_fold(
                FoldId(fold),
                runs.iter().filter(|run| run.fold == FoldId(fold)),
            )
        })
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    let aggregate = aggregate_all(&runs)?;
    Ok(SanitizedPolicyEvaluation {
        policy,
        policy_fingerprint,
        per_fold: folds,
        aggregate,
        runs: runs.into_boxed_slice(),
    })
}

pub(crate) fn reaggregate_sanitized(
    evaluation: &SanitizedPolicyEvaluation,
) -> Result<SanitizedPolicyEvaluation, SanitizedPolicyEvaluationError> {
    aggregate_policy(
        evaluation.policy.clone(),
        evaluation.policy_fingerprint,
        evaluation.runs.to_vec(),
    )
}

fn aggregate_fold<'a>(
    fold: FoldId,
    runs: impl Iterator<Item = &'a SanitizedPolicyRunResult>,
) -> Result<SanitizedFoldEvaluation, SanitizedPolicyEvaluationError> {
    let runs = runs.collect::<Vec<_>>();
    let mut result = SanitizedFoldEvaluation {
        fold,
        instance_count: runs.len() as u32,
        exact_completions: runs.iter().map(|run| u32::from(run.optimal)).sum(),
        completed: runs.iter().map(|run| u32::from(run.completed)).sum(),
        budget_exhausted: runs.iter().map(|run| u32::from(run.budget_exhausted)).sum(),
        dead_ends: runs.iter().map(|run| u32::from(run.dead_end)).sum(),
        invariant_failures: 0,
        summed_normalized_regret: crate::loomlab::experiment::aggregate_exact_regrets(
            runs.iter().filter_map(|run| run.regret),
        ),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        deterministic_work: WorkUnits(
            runs.iter()
                .map(|run| run.work.deterministic_total().0)
                .sum(),
        ),
        cache_hits: runs.iter().map(|run| run.cache_hits).sum(),
        cache_misses: runs.iter().map(|run| run.cache_misses).sum(),
        secondary_activations: runs.iter().map(|run| run.secondary_activations).sum(),
        secondary_action_changes: runs.iter().map(|run| run.secondary_action_changes).sum(),
        average_top_tier_size: ExactCountRatio {
            numerator: runs.iter().map(|run| run.total_top_tier_members).sum(),
            denominator: runs.iter().map(|run| run.decision_count).sum(),
        },
        maximum_top_tier_size: runs
            .iter()
            .map(|run| run.maximum_top_tier_size)
            .max()
            .unwrap_or(0),
        tie_break_reliance: runs.iter().map(|run| run.tie_break_reliance).sum(),
        counterfactual_null: merge_null(runs.iter().map(|run| run.counterfactual_null))?,
        run_hashes: runs
            .iter()
            .map(|run| run.policy_bundle_hash)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        result_hash: StableFoldResultHash(semantic_identity("loom.lab.atomic.b3r-fold", "pending")),
    };
    result.result_hash = fold_hash(&result);
    Ok(result)
}

fn aggregate_all(
    runs: &[SanitizedPolicyRunResult],
) -> Result<SanitizedPolicyAggregate, SanitizedPolicyEvaluationError> {
    let mut result = SanitizedPolicyAggregate {
        exact_completions: runs.iter().map(|run| u32::from(run.optimal)).sum(),
        completed: runs.iter().map(|run| u32::from(run.completed)).sum(),
        budget_exhausted: runs.iter().map(|run| u32::from(run.budget_exhausted)).sum(),
        dead_ends: runs.iter().map(|run| u32::from(run.dead_end)).sum(),
        invariant_failures: 0,
        summed_normalized_regret: crate::loomlab::experiment::aggregate_exact_regrets(
            runs.iter().filter_map(|run| run.regret),
        ),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        deterministic_work: WorkUnits(
            runs.iter()
                .map(|run| run.work.deterministic_total().0)
                .sum(),
        ),
        cache_hits: runs.iter().map(|run| run.cache_hits).sum(),
        cache_misses: runs.iter().map(|run| run.cache_misses).sum(),
        secondary_activations: runs.iter().map(|run| run.secondary_activations).sum(),
        secondary_action_changes: runs.iter().map(|run| run.secondary_action_changes).sum(),
        average_top_tier_size: ExactCountRatio {
            numerator: runs.iter().map(|run| run.total_top_tier_members).sum(),
            denominator: runs.iter().map(|run| run.decision_count).sum(),
        },
        maximum_top_tier_size: runs
            .iter()
            .map(|run| run.maximum_top_tier_size)
            .max()
            .unwrap_or(0),
        tie_break_reliance: runs.iter().map(|run| run.tie_break_reliance).sum(),
        counterfactual_null: merge_null(runs.iter().map(|run| run.counterfactual_null))?,
        aggregate_hash: StableAggregateResultHash(semantic_identity(
            "loom.lab.atomic.b3r-aggregate",
            "pending",
        )),
    };
    result.aggregate_hash = aggregate_hash(&result);
    Ok(result)
}

fn merge_null(
    values: impl Iterator<Item = NullBaselineDifferential>,
) -> Result<NullBaselineDifferential, SanitizedPolicyEvaluationError> {
    let mut result = NullBaselineDifferential::default();
    for value in values {
        result.metric_only_preserves =
            checked_add(result.metric_only_preserves, value.metric_only_preserves)?;
        result.null_only_preserves =
            checked_add(result.null_only_preserves, value.null_only_preserves)?;
        result.both_preserve = checked_add(result.both_preserve, value.both_preserve)?;
        result.neither_preserves = checked_add(result.neither_preserves, value.neither_preserves)?;
        result.decisions_changed_from_null = checked_add(
            result.decisions_changed_from_null,
            value.decisions_changed_from_null,
        )?;
    }
    Ok(result)
}

fn maximum_regret(values: impl Iterator<Item = ExactRegret>) -> Option<ExactRegret> {
    values.max_by(|left, right| left.cmp_value(*right))
}

fn run_hash(
    policy: &SanitizedDecisionPolicy,
    problem: StableProblemHash,
    trace: &DecisionTrace,
    records: &[SanitizedPolicyDecisionRecord],
    namespace: crate::loomlab::fingerprint::StablePolicyCacheNamespaceHash,
) -> Result<StableFoldResultHash, SanitizedPolicyEvaluationError> {
    let mut hash = writer("loom.lab.atomic.b3r-policy-run-v1");
    policy
        .fingerprint()
        .map_err(|_| SanitizedPolicyEvaluationError::Policy)?
        .0
        .write_canonical(&mut hash);
    problem.0.write_canonical(&mut hash);
    namespace.0.write_canonical(&mut hash);
    trace.fingerprint.0.write_canonical(&mut hash);
    let bytes =
        serde_json::to_vec(records).map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    hash.write_u64(bytes.len() as u64);
    hash.write_str(
        std::str::from_utf8(&bytes).map_err(|_| SanitizedPolicyEvaluationError::Execution)?,
    );
    Ok(StableFoldResultHash(hash.finish()))
}

fn fold_hash(result: &SanitizedFoldEvaluation) -> StableFoldResultHash {
    let mut hash = writer("loom.lab.atomic.b3r-fold-result-v1");
    hash.write_u8(result.fold.0);
    hash.write_u32(result.exact_completions);
    hash.write_str(&result.summed_normalized_regret.numerator_hex);
    hash.write_str(&result.summed_normalized_regret.denominator_hex);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.cache_hits);
    hash.write_u64(result.cache_misses);
    hash.write_u64(result.secondary_activations);
    hash.write_u64(result.secondary_action_changes);
    hash.write_u64(result.tie_break_reliance);
    hash.write_u64(result.average_top_tier_size.numerator);
    hash.write_u64(result.average_top_tier_size.denominator);
    for run in result.run_hashes.iter() {
        run.0.write_canonical(&mut hash);
    }
    StableFoldResultHash(hash.finish())
}

fn aggregate_hash(result: &SanitizedPolicyAggregate) -> StableAggregateResultHash {
    let mut hash = writer("loom.lab.atomic.b3r-aggregate-result-v1");
    hash.write_u32(result.exact_completions);
    hash.write_str(&result.summed_normalized_regret.numerator_hex);
    hash.write_str(&result.summed_normalized_regret.denominator_hex);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.cache_hits);
    hash.write_u64(result.cache_misses);
    hash.write_u64(result.secondary_activations);
    hash.write_u64(result.secondary_action_changes);
    hash.write_u64(result.tie_break_reliance);
    hash.write_u64(result.average_top_tier_size.numerator);
    hash.write_u64(result.average_top_tier_size.denominator);
    StableAggregateResultHash(hash.finish())
}

fn checked_add(left: u64, right: u64) -> Result<u64, SanitizedPolicyEvaluationError> {
    left.checked_add(right)
        .ok_or(SanitizedPolicyEvaluationError::Overflow)
}

pub(crate) fn compare_ratio(left: ExactCountRatio, right: ExactCountRatio) -> std::cmp::Ordering {
    match (left.denominator, right.denominator) {
        (0, 0) => std::cmp::Ordering::Equal,
        (0, _) => std::cmp::Ordering::Greater,
        (_, 0) => std::cmp::Ordering::Less,
        _ => (u128::from(left.numerator) * u128::from(right.denominator))
            .cmp(&(u128::from(right.numerator) * u128::from(left.denominator))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        AtomicMetricKey, MetricDirection, MetricTerm, SanitizedMetricTerm,
    };

    fn budget() -> ExecutorBudget {
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 10_000_000,
            max_metric_work: WorkUnits(1_000_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }

    fn term(key: AtomicMetricKey) -> SanitizedMetricTerm {
        SanitizedMetricTerm::from_term(MetricTerm::new(key, MetricDirection::Minimize)).unwrap()
    }

    #[test]
    fn discovery_evaluation_is_order_independent_and_cold_per_policy_instance() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let policies = [
            SanitizedDecisionPolicy::Single {
                term: term(AtomicMetricKey::CandidateEdgeWeight),
            },
            SanitizedDecisionPolicy::Single {
                term: term(AtomicMetricKey::SelectedMstReplacementSlack),
            },
        ];
        let (_, first) = evaluate_sanitized_policies(&config, budget(), &policies).unwrap();
        let mut reversed = policies.clone();
        reversed.reverse();
        let (_, second) = evaluate_sanitized_policies(&config, budget(), &reversed).unwrap();
        let first = first
            .iter()
            .map(|item| (item.policy_fingerprint, item.aggregate.clone()))
            .collect::<BTreeMap<_, _>>();
        let second = second
            .iter()
            .map(|item| (item.policy_fingerprint, item.aggregate.clone()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(first, second);
    }

    #[test]
    fn protected_profiles_fail_before_any_corpus_execution() {
        assert_eq!(
            evaluate_sanitized_policies(&TspCorpusConfig::ci_smoke(), budget(), &[]),
            Err(SanitizedPolicyEvaluationError::Corpus)
        );
    }
}
