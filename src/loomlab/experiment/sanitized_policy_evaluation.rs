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
    StablePolicyFingerprint, StableProblemHash, StableSanitizedAggregateHash,
    StableSanitizedFoldHash, StableSanitizedRunHash, semantic_identity, writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{CorpusPartition, CorpusProfile, TspCorpusConfig, load_for_induction};
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::num::{NonZeroU64, NonZeroUsize};
use std::sync::{Arc, Mutex, mpsc};

pub const B3R_PINNED_PHYSICAL_WORKERS: usize = 16;

/// Operational progress only. These events never enter policy identities,
/// deterministic work, certificates, report hashes, or corpus semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct B3rProgressLog {
    enabled: bool,
}

impl B3rProgressLog {
    pub const fn silent() -> Self {
        Self { enabled: false }
    }

    pub const fn stderr() -> Self {
        Self { enabled: true }
    }

    pub fn emit(self, phase: &'static str, completed: usize, total: usize) {
        if self.enabled {
            eprintln!("B3R_PROGRESS phase={phase} completed={completed} total={total}");
            let _ = std::io::stderr().flush();
            if let Ok(path) = std::env::var("LOOMLAB_B3R_PROGRESS_PATH")
                && let Ok(mut file) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
            {
                let event = serde_json::json!({
                    "phase": phase,
                    "completed": completed,
                    "total": total,
                });
                let _ = serde_json::to_writer(&mut file, &event);
                let _ = file.write_all(b"\n");
                let _ = file.flush();
                if phase.ends_with("completed") || phase.contains("shutdown") {
                    let _ = file.sync_data();
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct B3rPhysicalEvaluationConfig {
    pub schedule_version: u32,
    pub workers: NonZeroUsize,
}

impl B3rPhysicalEvaluationConfig {
    pub fn pinned() -> Self {
        Self {
            schedule_version: 1,
            workers: NonZeroUsize::new(B3R_PINNED_PHYSICAL_WORKERS).unwrap(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct B3rExecutionProvenance {
    pub schedule_version: u32,
    pub requested_workers: u16,
    pub effective_workers: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ExactCountRatio {
    NoObservations,
    Finite {
        numerator: u64,
        denominator: NonZeroU64,
    },
}

impl Default for ExactCountRatio {
    fn default() -> Self {
        Self::NoObservations
    }
}

impl ExactCountRatio {
    pub fn new(numerator: u64, denominator: u64) -> Result<Self, SanitizedPolicyEvaluationError> {
        if denominator == 0 {
            return if numerator == 0 {
                Ok(Self::NoObservations)
            } else {
                Err(SanitizedPolicyEvaluationError::Ratio)
            };
        }
        let divisor = gcd(numerator, denominator);
        Ok(Self::Finite {
            numerator: numerator / divisor,
            denominator: NonZeroU64::new(denominator / divisor).unwrap(),
        })
    }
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
    pub cache_namespace: crate::loomlab::fingerprint::StablePolicyCacheNamespaceHash,
    pub acquisition_evidence: Box<[SanitizedPolicyDecisionRecord]>,
    pub policy_bundle_hash: StableSanitizedRunHash,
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
    pub run_hashes: Box<[StableSanitizedRunHash]>,
    pub result_hash: StableSanitizedFoldHash,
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
    pub aggregate_hash: StableSanitizedAggregateHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyEvaluation {
    pub policy: SanitizedDecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub per_fold: [SanitizedFoldEvaluation; 4],
    pub aggregate: SanitizedPolicyAggregate,
    pub runs: Box<[SanitizedPolicyRunResult]>,
}

pub struct SanitizedPolicyInstanceBatch {
    pub manifest_ordinal: u32,
    pub problem: StableProblemHash,
    pub fold: FoldId,
    pub ordered_runs: Box<[(StablePolicyFingerprint, SanitizedPolicyRunResult)]>,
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
    #[error("certified B3r evaluation forbids wall-clock budgets")]
    NonDeterministicBudget,
    #[error("non-canonical exact ratio")]
    Ratio,
}

#[derive(Default)]
struct Accumulator {
    runs: Vec<SanitizedPolicyRunResult>,
}

struct EvaluationJob {
    policy_index: usize,
    problem: StableProblemHash,
    fold: FoldId,
    instance: Arc<TspExecutorInstance>,
    evaluator: Arc<EnumeratedOptimalCompletionEvaluator>,
    policy: SanitizedDecisionPolicy,
    budget: ExecutorBudget,
}

/// Discovery-only B3r evaluation. The executor receives an empty
/// representation bundle; every derived artifact is acquired by the
/// policy-local session after deterministic reservation.
pub fn evaluate_sanitized_policies(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
    evaluate_sanitized_policies_with_physical_config(
        config,
        budget,
        policies,
        B3rPhysicalEvaluationConfig::pinned(),
    )
}

/// Implements `impl:LAB-ATOMIC-B3R-SANITIZED-EVALUATION`.
pub fn evaluate_sanitized_policies_with_physical_config(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    physical: B3rPhysicalEvaluationConfig,
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
    evaluate_sanitized_policies_selected(
        config,
        budget,
        policies,
        physical,
        None,
        B3rProgressLog::silent(),
    )
}

pub fn evaluate_sanitized_policies_with_progress(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    physical: B3rPhysicalEvaluationConfig,
    progress: B3rProgressLog,
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
    evaluate_sanitized_policies_selected(config, budget, policies, physical, None, progress)
}

pub fn evaluate_sanitized_policies_on_selected_problems(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    physical: B3rPhysicalEvaluationConfig,
    selected_problems: &std::collections::BTreeSet<StableProblemHash>,
    progress: B3rProgressLog,
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
    evaluate_sanitized_policies_selected(
        config,
        budget,
        policies,
        physical,
        Some(selected_problems),
        progress,
    )
}

/// Maps one complete, policy-ordered instance batch at a time through one
/// evaluation-local worker pool. The coordinator callback runs sequentially
/// and must finish before the next instance is scheduled.
pub fn evaluate_sanitized_policy_instance_batches<F>(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    physical: B3rPhysicalEvaluationConfig,
    first_manifest_ordinal: u32,
    ordered_problems: &[StableProblemHash],
    progress: B3rProgressLog,
    mut publish_batch: F,
) -> Result<(DiscoveryFoldManifest, B3rExecutionProvenance), SanitizedPolicyEvaluationError>
where
    F: FnMut(SanitizedPolicyInstanceBatch) -> Result<(), SanitizedPolicyEvaluationError>,
{
    if config.profile != CorpusProfile::StructuralExtremesV2 {
        return Err(SanitizedPolicyEvaluationError::Corpus);
    }
    if budget.wall_clock_timeout.is_some() {
        return Err(SanitizedPolicyEvaluationError::NonDeterministicBudget);
    }
    if policies.is_empty() || ordered_problems.is_empty() {
        return Err(SanitizedPolicyEvaluationError::Policy);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| SanitizedPolicyEvaluationError::Corpus)?;
    let by_problem = corpus
        .instances
        .iter()
        .map(|instance| (instance.problem_hash, instance))
        .collect::<BTreeMap<_, _>>();
    if ordered_problems
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != ordered_problems.len()
        || ordered_problems
            .iter()
            .any(|problem| !by_problem.contains_key(problem))
    {
        return Err(SanitizedPolicyEvaluationError::Corpus);
    }
    for policy in policies {
        policy
            .validate()
            .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
    }
    let manifest = build_discovery_fold_manifest(config)
        .map_err(|_| SanitizedPolicyEvaluationError::Corpus)?;
    let effective_workers = physical.workers.get().min(policies.len());
    progress.emit("ledger.pool_started", effective_workers, effective_workers);
    std::thread::scope(|scope| -> Result<(), SanitizedPolicyEvaluationError> {
        let (job_sender, job_receiver) = mpsc::channel::<EvaluationJob>();
        let job_receiver = Arc::new(Mutex::new(job_receiver));
        let (result_sender, result_receiver) = mpsc::channel();
        let mut workers = Vec::with_capacity(effective_workers);
        for _ in 0..effective_workers {
            let jobs = Arc::clone(&job_receiver);
            let results = result_sender.clone();
            workers.push(scope.spawn(move || {
                loop {
                    let job = match jobs.lock() {
                        Ok(receiver) => receiver.recv(),
                        Err(_) => return,
                    };
                    let Ok(job) = job else { return };
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        job.policy
                            .fingerprint()
                            .map_err(|_| SanitizedPolicyEvaluationError::Policy)
                            .and_then(|fingerprint| {
                                evaluate_run(
                                    job.problem,
                                    job.fold,
                                    &job.instance,
                                    &*job.evaluator,
                                    &job.policy,
                                    job.budget,
                                )
                                .map(|run| (fingerprint, run))
                            })
                    }))
                    .unwrap_or(Err(SanitizedPolicyEvaluationError::Execution));
                    if results.send((job.policy_index, result)).is_err() {
                        return;
                    }
                }
            }));
        }
        drop(result_sender);
        for (ordinal, problem) in ordered_problems.iter().copied().enumerate() {
            progress.emit("ledger.instance_started", ordinal, ordered_problems.len());
            let corpus_instance = by_problem
                .get(&problem)
                .ok_or(SanitizedPolicyEvaluationError::Corpus)?;
            let instance = Arc::new(
                TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?,
            );
            let fold = manifest
                .fold_for(problem)
                .ok_or(SanitizedPolicyEvaluationError::Corpus)?;
            let evaluator = Arc::new(
                EnumeratedOptimalCompletionEvaluator::build(&instance)
                    .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?,
            );
            for (policy_index, policy) in policies.iter().enumerate() {
                job_sender
                    .send(EvaluationJob {
                        policy_index,
                        problem,
                        fold,
                        instance: Arc::clone(&instance),
                        evaluator: Arc::clone(&evaluator),
                        policy: policy.clone(),
                        budget,
                    })
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
            }
            let mut ordered = vec![None; policies.len()];
            let mut first_error = None;
            for _ in 0..policies.len() {
                let (index, result) = result_receiver
                    .recv()
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
                if index >= ordered.len() || ordered[index].is_some() {
                    first_error.get_or_insert(SanitizedPolicyEvaluationError::Execution);
                    continue;
                }
                match result {
                    Ok(value) => ordered[index] = Some(value),
                    Err(error) => {
                        first_error.get_or_insert(error);
                    }
                }
            }
            if let Some(error) = first_error {
                return Err(error);
            }
            publish_batch(SanitizedPolicyInstanceBatch {
                manifest_ordinal: first_manifest_ordinal
                    .checked_add(
                        u32::try_from(ordinal)
                            .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
                    )
                    .ok_or(SanitizedPolicyEvaluationError::Overflow)?,
                problem,
                fold,
                ordered_runs: ordered
                    .into_iter()
                    .map(|run| run.ok_or(SanitizedPolicyEvaluationError::Execution))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            })?;
            progress.emit(
                "ledger.instance_completed",
                ordinal + 1,
                ordered_problems.len(),
            );
        }
        progress.emit("ledger.pool_shutdown_started", 0, effective_workers);
        drop(job_sender);
        for (index, worker) in workers.into_iter().enumerate() {
            worker
                .join()
                .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
            progress.emit("ledger.worker_joined", index + 1, effective_workers);
        }
        progress.emit(
            "ledger.pool_shutdown_completed",
            effective_workers,
            effective_workers,
        );
        Ok(())
    })?;
    Ok((
        manifest,
        B3rExecutionProvenance {
            schedule_version: physical.schedule_version,
            requested_workers: u16::try_from(physical.workers.get())
                .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
            effective_workers: u16::try_from(effective_workers)
                .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
        },
    ))
}

fn evaluate_sanitized_policies_selected(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    physical: B3rPhysicalEvaluationConfig,
    selected_problems: Option<&std::collections::BTreeSet<StableProblemHash>>,
    progress: B3rProgressLog,
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
    if config.profile != CorpusProfile::StructuralExtremesV2 {
        return Err(SanitizedPolicyEvaluationError::Corpus);
    }
    if budget.wall_clock_timeout.is_some() {
        return Err(SanitizedPolicyEvaluationError::NonDeterministicBudget);
    }
    if policies.is_empty() {
        return Err(SanitizedPolicyEvaluationError::Policy);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| SanitizedPolicyEvaluationError::Corpus)?;
    let selected_instance_count = corpus
        .instances
        .iter()
        .filter(|instance| {
            selected_problems.is_none_or(|selected| selected.contains(&instance.problem_hash))
        })
        .count();
    progress.emit(
        "evaluation.corpus_loaded",
        selected_instance_count,
        selected_instance_count,
    );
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

    let effective_workers = physical.workers.get().min(policies.len());
    progress.emit(
        "evaluation.pool_started",
        effective_workers,
        effective_workers,
    );
    std::thread::scope(|scope| -> Result<(), SanitizedPolicyEvaluationError> {
        let (job_sender, job_receiver) = mpsc::channel::<EvaluationJob>();
        let job_receiver = Arc::new(Mutex::new(job_receiver));
        let (result_sender, result_receiver) = mpsc::channel();
        let mut workers = Vec::with_capacity(effective_workers);
        for _ in 0..effective_workers {
            let jobs = Arc::clone(&job_receiver);
            let results = result_sender.clone();
            workers.push(scope.spawn(move || {
                loop {
                    let job = match jobs.lock() {
                        Ok(receiver) => receiver.recv(),
                        Err(_) => return,
                    };
                    let Ok(job) = job else { return };
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        job.policy
                            .fingerprint()
                            .map_err(|_| SanitizedPolicyEvaluationError::Policy)
                            .and_then(|fingerprint| {
                                evaluate_run(
                                    job.problem,
                                    job.fold,
                                    &job.instance,
                                    &*job.evaluator,
                                    &job.policy,
                                    job.budget,
                                )
                                .map(|run| (fingerprint, run))
                            })
                    }))
                    .unwrap_or(Err(SanitizedPolicyEvaluationError::Execution));
                    if results.send((job.policy_index, result)).is_err() {
                        return;
                    }
                }
            }));
        }
        drop(result_sender);

        let mut completed_instances = 0_usize;
        for corpus_instance in corpus.instances.iter() {
            if selected_problems
                .is_some_and(|selected| !selected.contains(&corpus_instance.problem_hash))
            {
                continue;
            }
            progress.emit(
                "evaluation.instance_started",
                completed_instances,
                selected_instance_count,
            );
            let instance = Arc::new(
                TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?,
            );
            let fold = manifest
                .fold_for(corpus_instance.problem_hash)
                .ok_or(SanitizedPolicyEvaluationError::Corpus)?;
            let evaluator = Arc::new(
                EnumeratedOptimalCompletionEvaluator::build(&instance)
                    .map_err(|_| SanitizedPolicyEvaluationError::Oracle)?,
            );
            for (policy_index, policy) in policies.iter().enumerate() {
                job_sender
                    .send(EvaluationJob {
                        policy_index,
                        problem: corpus_instance.problem_hash,
                        fold,
                        instance: Arc::clone(&instance),
                        evaluator: Arc::clone(&evaluator),
                        policy: policy.clone(),
                        budget,
                    })
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
            }
            let mut ordered = vec![None; policies.len()];
            let mut first_error = None;
            for _ in 0..policies.len() {
                let (index, result) = result_receiver
                    .recv()
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
                if index >= ordered.len() || ordered[index].is_some() {
                    first_error.get_or_insert(SanitizedPolicyEvaluationError::Execution);
                    continue;
                }
                match result {
                    Ok(value) => ordered[index] = Some(value),
                    Err(error) => {
                        first_error.get_or_insert(error);
                    }
                }
            }
            if let Some(error) = first_error {
                return Err(error);
            }
            for item in ordered {
                let (fingerprint, run) = item.ok_or(SanitizedPolicyEvaluationError::Execution)?;
                accumulators
                    .get_mut(&fingerprint)
                    .ok_or(SanitizedPolicyEvaluationError::Policy)?
                    .runs
                    .push(run);
            }
            completed_instances = completed_instances
                .checked_add(1)
                .ok_or(SanitizedPolicyEvaluationError::Overflow)?;
            progress.emit(
                "evaluation.instance_completed",
                completed_instances,
                selected_instance_count,
            );
        }
        progress.emit("evaluation.pool_shutdown_started", 0, effective_workers);
        drop(job_sender);
        for (index, worker) in workers.into_iter().enumerate() {
            worker
                .join()
                .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
            progress.emit("evaluation.worker_joined", index + 1, effective_workers);
        }
        progress.emit(
            "evaluation.pool_shutdown_completed",
            effective_workers,
            effective_workers,
        );
        Ok(())
    })?;

    progress.emit("evaluation.aggregation_started", 0, policies.len());
    let mut evaluations = policies
        .iter()
        .enumerate()
        .map(|(index, policy)| {
            let fingerprint = policy
                .fingerprint()
                .map_err(|_| SanitizedPolicyEvaluationError::Policy)?;
            let evaluation = aggregate_policy(
                policy.clone(),
                fingerprint,
                accumulators
                    .remove(&fingerprint)
                    .ok_or(SanitizedPolicyEvaluationError::Policy)?
                    .runs,
            )?;
            if index + 1 == policies.len() || (index + 1) % 25 == 0 {
                progress.emit("evaluation.policy_aggregated", index + 1, policies.len());
            }
            Ok(evaluation)
        })
        .collect::<Result<Vec<_>, _>>()?;
    evaluations.sort_unstable_by_key(|evaluation| evaluation.policy_fingerprint);
    progress.emit("evaluation.completed", evaluations.len(), policies.len());
    Ok((
        manifest,
        evaluations.into_boxed_slice(),
        B3rExecutionProvenance {
            schedule_version: physical.schedule_version,
            requested_workers: u16::try_from(physical.workers.get())
                .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
            effective_workers: u16::try_from(effective_workers)
                .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
        },
    ))
}

pub fn evaluate_complete_sanitized_grammar(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<
    (
        DiscoveryFoldManifest,
        Box<[SanitizedPolicyEvaluation]>,
        B3rExecutionProvenance,
    ),
    SanitizedPolicyEvaluationError,
> {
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
    let cache_hits = checked_sum_u64(records.iter().map(|record| u64::from(record.cache_hits)))?;
    let cache_misses =
        checked_sum_u64(records.iter().map(|record| u64::from(record.cache_misses)))?;
    let mut result = SanitizedPolicyRunResult {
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
        cache_hits,
        cache_misses,
        secondary_activations,
        secondary_action_changes,
        total_top_tier_members: trace.tie_telemetry.total_top_tier_members,
        decision_count: trace.tie_telemetry.decision_count,
        maximum_top_tier_size: u16::try_from(trace.tie_telemetry.maximum_top_tier_size)
            .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
        tie_break_reliance: trace.tie_telemetry.tie_break_reliance_count,
        counterfactual_null: null,
        trace_hash: trace.fingerprint,
        cache_namespace: session.cache_namespace,
        acquisition_evidence: records.into_boxed_slice(),
        policy_bundle_hash: StableSanitizedRunHash(semantic_identity(
            "loom.lab.atomic.b3r-policy-run-v2",
            "pending",
        )),
    };
    result.policy_bundle_hash = run_hash(policy, &result)?;
    Ok(result)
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
    for run in &runs {
        if run_hash(&policy, run)? != run.policy_bundle_hash {
            return Err(SanitizedPolicyEvaluationError::Execution);
        }
    }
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
    let total_top_tier_members =
        checked_sum_u64(runs.iter().map(|run| run.total_top_tier_members))?;
    let decision_count = checked_sum_u64(runs.iter().map(|run| run.decision_count))?;
    let mut result = SanitizedFoldEvaluation {
        fold,
        instance_count: u32::try_from(runs.len())
            .map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
        exact_completions: checked_sum_u32(runs.iter().map(|run| u32::from(run.optimal)))?,
        completed: checked_sum_u32(runs.iter().map(|run| u32::from(run.completed)))?,
        budget_exhausted: checked_sum_u32(runs.iter().map(|run| u32::from(run.budget_exhausted)))?,
        dead_ends: checked_sum_u32(runs.iter().map(|run| u32::from(run.dead_end)))?,
        invariant_failures: 0,
        summed_normalized_regret: crate::loomlab::experiment::aggregate_exact_regrets_canonical(
            runs.iter().filter_map(|run| run.regret),
        ),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        deterministic_work: WorkUnits(checked_sum_u64(
            runs.iter().map(|run| run.work.deterministic_total().0),
        )?),
        cache_hits: checked_sum_u64(runs.iter().map(|run| run.cache_hits))?,
        cache_misses: checked_sum_u64(runs.iter().map(|run| run.cache_misses))?,
        secondary_activations: checked_sum_u64(runs.iter().map(|run| run.secondary_activations))?,
        secondary_action_changes: checked_sum_u64(
            runs.iter().map(|run| run.secondary_action_changes),
        )?,
        average_top_tier_size: ExactCountRatio::new(total_top_tier_members, decision_count)?,
        maximum_top_tier_size: runs
            .iter()
            .map(|run| run.maximum_top_tier_size)
            .max()
            .unwrap_or(0),
        tie_break_reliance: checked_sum_u64(runs.iter().map(|run| run.tie_break_reliance))?,
        counterfactual_null: merge_null(runs.iter().map(|run| run.counterfactual_null))?,
        run_hashes: runs
            .iter()
            .map(|run| run.policy_bundle_hash)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        result_hash: StableSanitizedFoldHash(semantic_identity(
            "loom.lab.atomic.b3r-fold-v2",
            "pending",
        )),
    };
    result.result_hash = fold_hash(&result)?;
    Ok(result)
}

fn aggregate_all(
    runs: &[SanitizedPolicyRunResult],
) -> Result<SanitizedPolicyAggregate, SanitizedPolicyEvaluationError> {
    let total_top_tier_members =
        checked_sum_u64(runs.iter().map(|run| run.total_top_tier_members))?;
    let decision_count = checked_sum_u64(runs.iter().map(|run| run.decision_count))?;
    let mut result = SanitizedPolicyAggregate {
        exact_completions: checked_sum_u32(runs.iter().map(|run| u32::from(run.optimal)))?,
        completed: checked_sum_u32(runs.iter().map(|run| u32::from(run.completed)))?,
        budget_exhausted: checked_sum_u32(runs.iter().map(|run| u32::from(run.budget_exhausted)))?,
        dead_ends: checked_sum_u32(runs.iter().map(|run| u32::from(run.dead_end)))?,
        invariant_failures: 0,
        summed_normalized_regret: crate::loomlab::experiment::aggregate_exact_regrets_canonical(
            runs.iter().filter_map(|run| run.regret),
        ),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        deterministic_work: WorkUnits(checked_sum_u64(
            runs.iter().map(|run| run.work.deterministic_total().0),
        )?),
        cache_hits: checked_sum_u64(runs.iter().map(|run| run.cache_hits))?,
        cache_misses: checked_sum_u64(runs.iter().map(|run| run.cache_misses))?,
        secondary_activations: checked_sum_u64(runs.iter().map(|run| run.secondary_activations))?,
        secondary_action_changes: checked_sum_u64(
            runs.iter().map(|run| run.secondary_action_changes),
        )?,
        average_top_tier_size: ExactCountRatio::new(total_top_tier_members, decision_count)?,
        maximum_top_tier_size: runs
            .iter()
            .map(|run| run.maximum_top_tier_size)
            .max()
            .unwrap_or(0),
        tie_break_reliance: checked_sum_u64(runs.iter().map(|run| run.tie_break_reliance))?,
        counterfactual_null: merge_null(runs.iter().map(|run| run.counterfactual_null))?,
        aggregate_hash: StableSanitizedAggregateHash(semantic_identity(
            "loom.lab.atomic.b3r-aggregate-v2",
            "pending",
        )),
    };
    result.aggregate_hash = aggregate_hash(&result)?;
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
    result: &SanitizedPolicyRunResult,
) -> Result<StableSanitizedRunHash, SanitizedPolicyEvaluationError> {
    let mut hash = writer("loom.lab.atomic.b3r-policy-run-v2");
    policy
        .fingerprint()
        .map_err(|_| SanitizedPolicyEvaluationError::Policy)?
        .0
        .write_canonical(&mut hash);
    result.problem.0.write_canonical(&mut hash);
    hash.write_u8(result.fold.0);
    hash.write_u8(u8::from(result.completed));
    hash.write_u8(u8::from(result.budget_exhausted));
    hash.write_u8(u8::from(result.dead_end));
    hash.write_u8(u8::from(result.optimal));
    write_option_u64(&mut hash, result.tour_cost);
    hash.write_u64(result.optimal_cost);
    write_option_regret(&mut hash, result.regret);
    write_execution_work(&mut hash, result.work);
    hash.write_u64(result.cache_hits);
    hash.write_u64(result.cache_misses);
    hash.write_u64(result.secondary_activations);
    hash.write_u64(result.secondary_action_changes);
    hash.write_u64(result.total_top_tier_members);
    hash.write_u64(result.decision_count);
    hash.write_u32(u32::from(result.maximum_top_tier_size));
    hash.write_u64(result.tie_break_reliance);
    write_null(&mut hash, result.counterfactual_null);
    result.trace_hash.0.write_canonical(&mut hash);
    result.cache_namespace.0.write_canonical(&mut hash);
    hash.write_u64(result.acquisition_evidence.len() as u64);
    for record in result.acquisition_evidence.iter() {
        record.state.0.write_canonical(&mut hash);
        write_acquisition_hash(&mut hash, &record.primary);
        if let Some(secondary) = &record.secondary {
            hash.write_u8(1);
            write_acquisition_hash(&mut hash, secondary);
        } else {
            hash.write_u8(0);
        }
        if let Some(bundle) = record.primary_bundle {
            hash.write_u8(1);
            bundle.0.write_canonical(&mut hash);
        } else {
            hash.write_u8(0);
        }
        if let Some(bundle) = record.secondary_bundle {
            hash.write_u8(1);
            bundle.0.write_canonical(&mut hash);
        } else {
            hash.write_u8(0);
        }
        hash.write_u32(record.cache_hits);
        hash.write_u32(record.cache_misses);
        hash.write_u64(record.selection_preorder.primary_tiers.len() as u64);
        for tier in record.selection_preorder.primary_tiers.iter() {
            hash.write_u64(tier.len() as u64);
            for edge in tier.iter() {
                hash.write_u32(u32::from(edge.left));
                hash.write_u32(u32::from(edge.right));
            }
        }
        hash.write_u64(record.selection_preorder.refined_primary_top.len() as u64);
        for tier in record.selection_preorder.refined_primary_top.iter() {
            hash.write_u64(tier.len() as u64);
            for edge in tier.iter() {
                hash.write_u32(u32::from(edge.left));
                hash.write_u32(u32::from(edge.right));
            }
        }
        hash.write_u64(record.selection_preorder.selected_top_tier.len() as u64);
        for edge in record.selection_preorder.selected_top_tier.iter() {
            hash.write_u32(u32::from(edge.left));
            hash.write_u32(u32::from(edge.right));
        }
        hash.write_u64(record.published_artifacts.len() as u64);
        for artifact in record.published_artifacts.iter() {
            artifact.0.write_canonical(&mut hash);
        }
    }
    Ok(StableSanitizedRunHash(hash.finish()))
}

fn write_acquisition_hash(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    quote: &crate::loomlab::atomic_metric::AcquisitionWorkQuote,
) {
    hash.write_u64(quote.fingerprint_computation_work.0);
    hash.write_u64(quote.cache_lookup_work.0);
    hash.write_u64(quote.artifact_validation_work.0);
    hash.write_u64(quote.missing_representation_work.0);
    hash.write_u64(quote.observation_work.0);
    hash.write_u64(quote.total_work.0);
    hash.write_u64(quote.required_representations.len() as u64);
    for requirement in quote.required_representations.iter() {
        requirement.schema.0.write_canonical(hash);
        hash.write_u8(match requirement.scope {
            crate::loomlab::atomic_metric::RepresentationAcquisitionScope::Instance => 0,
            crate::loomlab::atomic_metric::RepresentationAcquisitionScope::SemanticState => 1,
            crate::loomlab::atomic_metric::RepresentationAcquisitionScope::Action => 2,
        });
        requirement.source_fingerprint.0.write_canonical(hash);
    }
    hash.write_u64(quote.already_published.len() as u64);
    for artifact in quote.already_published.iter() {
        artifact.0.write_canonical(hash);
    }
    hash.write_u64(quote.missing.len() as u64);
    for schema in quote.missing.iter() {
        schema.0.write_canonical(hash);
    }
}

fn fold_hash(
    result: &SanitizedFoldEvaluation,
) -> Result<StableSanitizedFoldHash, SanitizedPolicyEvaluationError> {
    let mut hash = writer("loom.lab.atomic.b3r-fold-result-v2");
    hash.write_u8(result.fold.0);
    hash.write_u32(result.instance_count);
    hash.write_u32(result.exact_completions);
    hash.write_u32(result.completed);
    hash.write_u32(result.budget_exhausted);
    hash.write_u32(result.dead_ends);
    hash.write_u32(result.invariant_failures);
    write_regret_aggregate(&mut hash, &result.summed_normalized_regret)?;
    write_option_regret(&mut hash, result.maximum_regret);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.cache_hits);
    hash.write_u64(result.cache_misses);
    hash.write_u64(result.secondary_activations);
    hash.write_u64(result.secondary_action_changes);
    write_ratio(&mut hash, result.average_top_tier_size);
    hash.write_u32(u32::from(result.maximum_top_tier_size));
    hash.write_u64(result.tie_break_reliance);
    write_null(&mut hash, result.counterfactual_null);
    hash.write_u64(result.run_hashes.len() as u64);
    for run in result.run_hashes.iter() {
        run.0.write_canonical(&mut hash);
    }
    Ok(StableSanitizedFoldHash(hash.finish()))
}

fn aggregate_hash(
    result: &SanitizedPolicyAggregate,
) -> Result<StableSanitizedAggregateHash, SanitizedPolicyEvaluationError> {
    let mut hash = writer("loom.lab.atomic.b3r-aggregate-result-v2");
    hash.write_u32(result.exact_completions);
    hash.write_u32(result.completed);
    hash.write_u32(result.budget_exhausted);
    hash.write_u32(result.dead_ends);
    hash.write_u32(result.invariant_failures);
    write_regret_aggregate(&mut hash, &result.summed_normalized_regret)?;
    write_option_regret(&mut hash, result.maximum_regret);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.cache_hits);
    hash.write_u64(result.cache_misses);
    hash.write_u64(result.secondary_activations);
    hash.write_u64(result.secondary_action_changes);
    write_ratio(&mut hash, result.average_top_tier_size);
    hash.write_u32(u32::from(result.maximum_top_tier_size));
    hash.write_u64(result.tie_break_reliance);
    write_null(&mut hash, result.counterfactual_null);
    Ok(StableSanitizedAggregateHash(hash.finish()))
}

fn write_option_u64(hash: &mut crate::loomlab::fingerprint::StableHashWriter, value: Option<u64>) {
    match value {
        Some(value) => {
            hash.write_u8(1);
            hash.write_u64(value);
        }
        None => hash.write_u8(0),
    }
}

fn write_option_regret(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    value: Option<ExactRegret>,
) {
    match value {
        Some(value) => {
            hash.write_u8(1);
            hash.write_u64(value.excess_cost);
            hash.write_u64(value.optimal_cost.get());
        }
        None => hash.write_u8(0),
    }
}

fn write_execution_work(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    work: ExecutionWork,
) {
    hash.write_u64(work.states_expanded);
    hash.write_u64(work.admissible_action_measurements);
    hash.write_u64(work.metric_work.0);
    hash.write_u64(work.transition_work.0);
    hash.write_u64(work.admissibility_work.edges_examined);
    hash.write_u64(work.admissibility_work.selected_edge_checks);
    hash.write_u64(work.admissibility_work.degree_checks);
    hash.write_u64(work.admissibility_work.component_checks);
    hash.write_u64(work.admissibility_work.final_closure_checks);
}

fn write_null(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    value: NullBaselineDifferential,
) {
    hash.write_u64(value.metric_only_preserves);
    hash.write_u64(value.null_only_preserves);
    hash.write_u64(value.both_preserve);
    hash.write_u64(value.neither_preserves);
    hash.write_u64(value.decisions_changed_from_null);
}

fn write_ratio(hash: &mut crate::loomlab::fingerprint::StableHashWriter, ratio: ExactCountRatio) {
    match ratio {
        ExactCountRatio::NoObservations => hash.write_u8(0),
        ExactCountRatio::Finite {
            numerator,
            denominator,
        } => {
            hash.write_u8(1);
            hash.write_u64(numerator);
            hash.write_u64(denominator.get());
        }
    }
}

fn write_regret_aggregate(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    value: &DynamicExactRegretAggregate,
) -> Result<(), SanitizedPolicyEvaluationError> {
    value
        .validate_canonical()
        .map_err(|_| SanitizedPolicyEvaluationError::Ratio)?;
    hash.write_str(&value.numerator_hex);
    hash.write_str(&value.denominator_hex);
    hash.write_u64(
        u64::try_from(value.sample_count).map_err(|_| SanitizedPolicyEvaluationError::Overflow)?,
    );
    Ok(())
}

fn checked_add(left: u64, right: u64) -> Result<u64, SanitizedPolicyEvaluationError> {
    left.checked_add(right)
        .ok_or(SanitizedPolicyEvaluationError::Overflow)
}

fn checked_sum_u64(
    values: impl IntoIterator<Item = u64>,
) -> Result<u64, SanitizedPolicyEvaluationError> {
    values.into_iter().try_fold(0_u64, checked_add)
}

fn checked_sum_u32(
    values: impl IntoIterator<Item = u32>,
) -> Result<u32, SanitizedPolicyEvaluationError> {
    values.into_iter().try_fold(0_u32, |sum, value| {
        sum.checked_add(value)
            .ok_or(SanitizedPolicyEvaluationError::Overflow)
    })
}

const fn gcd(mut left: u64, mut right: u64) -> u64 {
    while right != 0 {
        let next = left % right;
        left = right;
        right = next;
    }
    if left == 0 { 1 } else { left }
}

pub(crate) fn compare_ratio(left: ExactCountRatio, right: ExactCountRatio) -> std::cmp::Ordering {
    match (left, right) {
        (ExactCountRatio::NoObservations, ExactCountRatio::NoObservations) => {
            std::cmp::Ordering::Equal
        }
        (ExactCountRatio::NoObservations, _) => std::cmp::Ordering::Greater,
        (_, ExactCountRatio::NoObservations) => std::cmp::Ordering::Less,
        (
            ExactCountRatio::Finite {
                numerator: left_num,
                denominator: left_den,
            },
            ExactCountRatio::Finite {
                numerator: right_num,
                denominator: right_den,
            },
        ) => (u128::from(left_num) * u128::from(right_den.get()))
            .cmp(&(u128::from(right_num) * u128::from(left_den.get()))),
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
        let (_, first, _) = evaluate_sanitized_policies(&config, budget(), &policies).unwrap();
        let mut reversed = policies.clone();
        reversed.reverse();
        let (_, second, _) = evaluate_sanitized_policies(&config, budget(), &reversed).unwrap();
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

    #[test]
    fn exact_count_ratio_is_canonical_and_distinguishes_no_observations() {
        assert_eq!(
            ExactCountRatio::new(2, 4).unwrap(),
            ExactCountRatio::Finite {
                numerator: 1,
                denominator: NonZeroU64::new(2).unwrap(),
            }
        );
        assert_eq!(
            ExactCountRatio::new(0, 17).unwrap(),
            ExactCountRatio::Finite {
                numerator: 0,
                denominator: NonZeroU64::new(1).unwrap(),
            }
        );
        assert_eq!(
            ExactCountRatio::new(0, 0).unwrap(),
            ExactCountRatio::NoObservations
        );
        assert_eq!(
            ExactCountRatio::new(3, 0),
            Err(SanitizedPolicyEvaluationError::Ratio)
        );
    }

    #[test]
    fn certified_evaluation_rejects_wall_clock_and_empty_policy_set() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let mut timed = budget();
        timed.wall_clock_timeout = Some(std::time::Duration::ZERO);
        assert_eq!(
            evaluate_sanitized_policies(&config, timed, &[SanitizedDecisionPolicy::AllTied]),
            Err(SanitizedPolicyEvaluationError::NonDeterministicBudget)
        );
        assert_eq!(
            evaluate_sanitized_policies(&config, budget(), &[]),
            Err(SanitizedPolicyEvaluationError::Policy)
        );
    }

    #[test]
    fn pinned_parallel_schedule_is_repeatable_for_semantic_results() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let policies = [
            SanitizedDecisionPolicy::AllTied,
            SanitizedDecisionPolicy::Single {
                term: term(AtomicMetricKey::CandidateEdgeWeight),
            },
            SanitizedDecisionPolicy::Single {
                term: term(AtomicMetricKey::SelectedMstReplacementSlack),
            },
        ];
        let one = B3rPhysicalEvaluationConfig {
            schedule_version: 1,
            workers: NonZeroUsize::new(1).unwrap(),
        };
        let pinned = B3rPhysicalEvaluationConfig::pinned();
        let two = B3rPhysicalEvaluationConfig {
            schedule_version: 1,
            workers: NonZeroUsize::new(2).unwrap(),
        };
        let (_, serial, _) =
            evaluate_sanitized_policies_with_physical_config(&config, budget(), &policies, one)
                .unwrap();
        let (_, parallel_two, _) =
            evaluate_sanitized_policies_with_physical_config(&config, budget(), &policies, two)
                .unwrap();
        let (_, parallel_a, _) =
            evaluate_sanitized_policies_with_physical_config(&config, budget(), &policies, pinned)
                .unwrap();
        let (_, parallel_b, _) =
            evaluate_sanitized_policies_with_physical_config(&config, budget(), &policies, pinned)
                .unwrap();
        assert_eq!(serial, parallel_a);
        assert_eq!(serial, parallel_two);
        assert_eq!(parallel_a, parallel_b);

        let base = serial[0].clone();
        let assert_tampered = |mut evaluation: SanitizedPolicyEvaluation| {
            assert_eq!(
                reaggregate_sanitized(&evaluation),
                Err(SanitizedPolicyEvaluationError::Execution)
            );
            // Prevent accidental optimization of the mutable binding in this
            // test helper from hiding ownership mistakes in future edits.
            evaluation.runs = Box::new([]);
        };
        let mut changed = base.clone();
        changed.runs[0].completed = !changed.runs[0].completed;
        assert_tampered(changed);
        let mut changed = base.clone();
        changed.runs[0].fold = FoldId((changed.runs[0].fold.0 + 1) % 4);
        assert_tampered(changed);
        let mut changed = base.clone();
        changed.runs[0].work.metric_work.0 += 1;
        assert_tampered(changed);
        let mut changed = base.clone();
        changed.runs[0].counterfactual_null.both_preserve += 1;
        assert_tampered(changed);
        let mut changed = base.clone();
        changed.runs[0].cache_hits += 1;
        assert_tampered(changed);
        let mut changed = base;
        changed.runs[0].acquisition_evidence[0].cache_hits += 1;
        assert_tampered(changed);
    }

    #[test]
    #[ignore = "exhaustive 1/2/pinned scheduling matrix over the complete grammar"]
    fn complete_grammar_is_schedule_independent_on_predeclared_smoke_instances() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let corpus = load_for_induction(&config, CorpusPartition::Discovery).unwrap();
        let mut selected = std::collections::BTreeSet::new();
        let mut families = std::collections::BTreeSet::new();
        for instance in corpus.instances.iter() {
            if families.insert(instance.family) {
                selected.insert(instance.problem_hash);
            }
        }
        selected.insert(
            corpus
                .instances
                .iter()
                .find(|instance| instance.instance.matrix.city_count == 6)
                .unwrap()
                .problem_hash,
        );
        selected.insert(
            corpus
                .instances
                .iter()
                .find(|instance| instance.instance.matrix.city_count == 10)
                .unwrap()
                .problem_hash,
        );
        let policies = sanitized_policies();
        let run = |workers| {
            evaluate_sanitized_policies_selected(
                &config,
                budget(),
                &policies,
                B3rPhysicalEvaluationConfig {
                    schedule_version: 1,
                    workers: NonZeroUsize::new(workers).unwrap(),
                },
                Some(&selected),
                B3rProgressLog::silent(),
            )
            .unwrap()
            .1
        };
        assert_eq!(run(1), run(2));
        assert_eq!(run(1), run(B3R_PINNED_PHYSICAL_WORKERS));
    }
}
