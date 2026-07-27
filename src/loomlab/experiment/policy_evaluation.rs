use crate::loomlab::atomic_metric::{
    AvailableRepresentationBundle, DecisionPolicy, DecisionTrace,
    DeterministicSelectedMinimumSpanningTree, ExactPolicyRanker, ExecutionWork, ExecutorBudget,
    ExecutorConfig, ExecutorOutcome, MetricTerm, PolicyDecisionRecord, SearchMode,
    TspExecutorInstance, admissible_actions, all_bounded_policies, apply_transition,
    execute_single_trajectory, replay_decision_trace,
};
use crate::loomlab::experiment::{
    DynamicExactRegretAggregate, EnumeratedOptimalCompletionEvaluator, NullBaselineDifferential,
    OptimalCompletionEvaluator, OracleEvaluationError,
};
use crate::loomlab::fingerprint::{
    StableAggregateResultHash, StableAlgorithmId, StableCorpusHash, StableFoldHash,
    StableFoldManifestHash, StableFoldResultHash, StablePolicyFingerprint, StableProblemHash,
    semantic_identity, writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{
    CorpusPartition, TspCorpus, TspCorpusConfig, TspInstanceFamily, load_for_induction,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const DISCOVERY_FOLD_COUNT: usize = 4;
pub const STRUCTURAL_V2_CELL_INSTANCES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct FoldId(pub u8);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FoldAssignment {
    pub problem: StableProblemHash,
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub fold: FoldId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DiscoveryFoldManifest {
    pub schema_version: u32,
    pub discovery_corpus_hash: StableCorpusHash,
    pub assignment_algorithm: StableAlgorithmId,
    pub assignments: Box<[FoldAssignment]>,
    pub folds: [StableFoldHash; DISCOVERY_FOLD_COUNT],
    pub manifest_hash: StableFoldManifestHash,
}

impl DiscoveryFoldManifest {
    pub fn fold_for(&self, problem: StableProblemHash) -> Option<FoldId> {
        self.assignments
            .binary_search_by_key(&problem, |assignment| assignment.problem)
            .ok()
            .map(|index| self.assignments[index].fold)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PolicyEvaluationError {
    #[error("B3 can access only the structural-v2 discovery corpus")]
    Corpus,
    #[error("discovery fold stratification is malformed")]
    FoldManifest,
    #[error("policy grammar or identity is invalid")]
    Policy,
    #[error("policy execution did not satisfy the B3 contract")]
    Execution,
    #[error("offline exact evaluation failed")]
    Oracle,
    #[error("policy evaluation arithmetic overflowed")]
    Overflow,
}

/// Implements `impl:LAB-ATOMIC-DISCOVERY-FOLDS`.
pub fn build_discovery_fold_manifest(
    config: &TspCorpusConfig,
) -> Result<DiscoveryFoldManifest, PolicyEvaluationError> {
    let corpus = load_b3_discovery(config)?;
    let mut cells = BTreeMap::<(TspInstanceFamily, u16), Vec<StableProblemHash>>::new();
    for instance in corpus.instances.iter() {
        cells
            .entry((instance.family, instance.city_count as u16))
            .or_default()
            .push(instance.problem_hash);
    }
    if cells.len() != 25
        || cells
            .values()
            .any(|instances| instances.len() != STRUCTURAL_V2_CELL_INSTANCES)
    {
        return Err(PolicyEvaluationError::FoldManifest);
    }
    let mut assignments = Vec::with_capacity(corpus.instances.len());
    for ((family, city_count), mut problems) in cells {
        problems.sort_unstable();
        for (index, problem) in problems.into_iter().enumerate() {
            assignments.push(FoldAssignment {
                problem,
                family,
                city_count,
                fold: FoldId((index % DISCOVERY_FOLD_COUNT) as u8),
            });
        }
    }
    assignments.sort_unstable_by_key(|assignment| assignment.problem);
    let algorithm = StableAlgorithmId(semantic_identity(
        "loom.lab.atomic.discovery-fold-algorithm",
        "group-family-size-sort-problem-hash-modulo-four-v1",
    ));
    let folds = std::array::from_fn(|fold| fold_hash(FoldId(fold as u8), &assignments));
    let mut manifest = DiscoveryFoldManifest {
        schema_version: 1,
        discovery_corpus_hash: corpus.identity.corpus_hash,
        assignment_algorithm: algorithm,
        assignments: assignments.into_boxed_slice(),
        folds,
        manifest_hash: StableFoldManifestHash(semantic_identity(
            "loom.lab.atomic.discovery-fold-manifest",
            "pending",
        )),
    };
    manifest.manifest_hash = fold_manifest_hash(&manifest);
    validate_fold_manifest(&corpus, &manifest)?;
    Ok(manifest)
}

fn load_b3_discovery(config: &TspCorpusConfig) -> Result<TspCorpus, PolicyEvaluationError> {
    if config.profile != crate::loomlab::tsp::CorpusProfile::StructuralExtremesV2 {
        return Err(PolicyEvaluationError::Corpus);
    }
    load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| PolicyEvaluationError::Corpus)
}

fn validate_fold_manifest(
    corpus: &TspCorpus,
    manifest: &DiscoveryFoldManifest,
) -> Result<(), PolicyEvaluationError> {
    if manifest.discovery_corpus_hash != corpus.identity.corpus_hash
        || manifest.assignments.len() != corpus.instances.len()
        || manifest.manifest_hash != fold_manifest_hash(manifest)
    {
        return Err(PolicyEvaluationError::FoldManifest);
    }
    let corpus_problems = corpus
        .instances
        .iter()
        .map(|instance| instance.problem_hash)
        .collect::<BTreeSet<_>>();
    let assigned = manifest
        .assignments
        .iter()
        .map(|assignment| assignment.problem)
        .collect::<BTreeSet<_>>();
    if assigned != corpus_problems || assigned.len() != manifest.assignments.len() {
        return Err(PolicyEvaluationError::FoldManifest);
    }
    let mut strata = BTreeMap::<(FoldId, TspInstanceFamily, u16), usize>::new();
    for assignment in manifest.assignments.iter() {
        *strata
            .entry((assignment.fold, assignment.family, assignment.city_count))
            .or_default() += 1;
    }
    if strata.len() != 100 || strata.values().any(|count| *count != 2) {
        return Err(PolicyEvaluationError::FoldManifest);
    }
    Ok(())
}

fn fold_hash(fold: FoldId, assignments: &[FoldAssignment]) -> StableFoldHash {
    let mut hash = writer("loom.lab.atomic.discovery-fold-v1");
    hash.write_u8(fold.0);
    for assignment in assignments
        .iter()
        .filter(|assignment| assignment.fold == fold)
    {
        assignment.problem.0.write_canonical(&mut hash);
        hash.write_u8(assignment.family as u8);
        hash.write_u32(u32::from(assignment.city_count));
    }
    StableFoldHash(hash.finish())
}

fn fold_manifest_hash(manifest: &DiscoveryFoldManifest) -> StableFoldManifestHash {
    let mut hash = writer("loom.lab.atomic.discovery-fold-manifest-v1");
    hash.write_u32(manifest.schema_version);
    manifest.discovery_corpus_hash.0.write_canonical(&mut hash);
    manifest.assignment_algorithm.0.write_canonical(&mut hash);
    for fold in manifest.folds {
        fold.0.write_canonical(&mut hash);
    }
    StableFoldManifestHash(hash.finish())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyRunResult {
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
    pub representation_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub tie_break_reliance: u64,
    pub null_differential: NullBaselineDifferential,
    pub trace_hash: crate::loomlab::fingerprint::StableDecisionTraceFingerprint,
    pub policy_bundle_hash: StableFoldResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyFoldResult {
    pub fold: FoldId,
    pub instance_count: u32,
    pub exact_optimal_completions: u32,
    pub completed: u32,
    pub budget_exhausted: u32,
    pub dead_ends: u32,
    pub invariant_failures: u32,
    pub summed_exact_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub tie_break_reliance: u64,
    pub counterfactual_null: NullBaselineDifferential,
    pub run_hashes: Box<[StableFoldResultHash]>,
    pub result_hash: StableFoldResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyAggregateResult {
    pub exact_optimal_completions: u32,
    pub minimum_fold_optimal_completions: u32,
    pub completed: u32,
    pub budget_exhausted: u32,
    pub dead_ends: u32,
    pub invariant_failures: u32,
    pub summed_exact_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub worst_fold_maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub tie_break_reliance: u64,
    pub counterfactual_null: NullBaselineDifferential,
    pub aggregate_hash: StableAggregateResultHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyEvaluation {
    pub policy: DecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub folds: [PolicyFoldResult; DISCOVERY_FOLD_COUNT],
    pub aggregate: PolicyAggregateResult,
    pub runs: Box<[PolicyRunResult]>,
}

#[derive(Default)]
struct PolicyRunsAccumulator {
    runs: Vec<PolicyRunResult>,
}

/// Implements `impl:LAB-ATOMIC-POLICY-FOLD-EVALUATION`.
pub fn evaluate_bounded_policies(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[DecisionPolicy],
) -> Result<(DiscoveryFoldManifest, Box<[PolicyEvaluation]>), PolicyEvaluationError> {
    let corpus = load_b3_discovery(config)?;
    let manifest = build_discovery_fold_manifest(config)?;
    let mut accumulators = policies
        .iter()
        .map(|policy| {
            let fingerprint = policy
                .fingerprint()
                .map_err(|_| PolicyEvaluationError::Policy)?;
            Ok((fingerprint, PolicyRunsAccumulator::default()))
        })
        .collect::<Result<BTreeMap<_, _>, PolicyEvaluationError>>()?;
    if accumulators.len() != policies.len() {
        return Err(PolicyEvaluationError::Policy);
    }

    for corpus_instance in corpus.instances.iter() {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| PolicyEvaluationError::Execution)?;
        let selected_mst = DeterministicSelectedMinimumSpanningTree::current_prim(&instance)
            .map_err(|_| PolicyEvaluationError::Execution)?;
        let representation_work = selected_mst.construction_work;
        let representations =
            AvailableRepresentationBundle::default().with_selected_mst(selected_mst);
        let evaluator =
            EnumeratedOptimalCompletionEvaluator::build(&instance).map_err(map_oracle)?;
        let fold = manifest
            .fold_for(corpus_instance.problem_hash)
            .ok_or(PolicyEvaluationError::FoldManifest)?;
        let workers = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(policies.len().max(1));
        let chunk_size = policies.len().div_ceil(workers);
        let batch = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in policies.chunks(chunk_size) {
                handles.push(scope.spawn(|| {
                    chunk
                        .iter()
                        .map(|policy| {
                            let run = evaluate_policy_run(
                                corpus_instance.problem_hash,
                                fold,
                                &instance,
                                &representations,
                                representation_work,
                                &evaluator,
                                policy,
                                budget,
                            )?;
                            Ok((
                                policy
                                    .fingerprint()
                                    .map_err(|_| PolicyEvaluationError::Policy)?,
                                run,
                            ))
                        })
                        .collect::<Result<Vec<_>, PolicyEvaluationError>>()
                }));
            }
            let mut batch = Vec::with_capacity(policies.len());
            for handle in handles {
                batch.extend(
                    handle
                        .join()
                        .map_err(|_| PolicyEvaluationError::Execution)??,
                );
            }
            Ok::<_, PolicyEvaluationError>(batch)
        })?;
        for (fingerprint, run) in batch {
            accumulators
                .get_mut(&fingerprint)
                .expect("policy accumulator")
                .runs
                .push(run);
        }
    }
    let mut evaluations = policies
        .iter()
        .map(|policy| {
            let fingerprint = policy
                .fingerprint()
                .map_err(|_| PolicyEvaluationError::Policy)?;
            let accumulator = accumulators
                .remove(&fingerprint)
                .ok_or(PolicyEvaluationError::Policy)?;
            aggregate_policy(policy.clone(), fingerprint, accumulator.runs)
        })
        .collect::<Result<Vec<_>, PolicyEvaluationError>>()?;
    evaluations.sort_unstable_by_key(|evaluation| evaluation.policy_fingerprint);
    Ok((manifest, evaluations.into_boxed_slice()))
}

pub fn evaluate_complete_bounded_grammar(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<(DiscoveryFoldManifest, Box<[PolicyEvaluation]>), PolicyEvaluationError> {
    evaluate_bounded_policies(config, budget, &all_bounded_policies())
}

fn policy_uses_selected_mst(policy: &DecisionPolicy) -> bool {
    let uses = |term: MetricTerm| {
        term.key().is_some_and(|key| {
            crate::loomlab::atomic_metric::AtomicMetricKey::SELECTED_MST.contains(&key)
        })
    };
    match policy {
        DecisionPolicy::AllTied => false,
        DecisionPolicy::Single { term } => uses(*term),
        DecisionPolicy::Lexicographic2 { primary, secondary } => uses(*primary) || uses(*secondary),
    }
}

fn evaluate_policy_run(
    problem: StableProblemHash,
    fold: FoldId,
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    selected_mst_work: WorkUnits,
    evaluator: &impl OptimalCompletionEvaluator,
    policy: &DecisionPolicy,
    budget: ExecutorBudget,
) -> Result<PolicyRunResult, PolicyEvaluationError> {
    let ranker =
        ExactPolicyRanker::new(policy.clone(), true).map_err(|_| PolicyEvaluationError::Policy)?;
    let outcome = execute_single_trajectory(
        instance,
        representations,
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget,
        },
    );
    let records = ranker.take_records();
    let representation_work = if policy_uses_selected_mst(policy) {
        selected_mst_work
    } else {
        WorkUnits(0)
    };
    let optimal_cost = evaluator
        .global_optimum_cost(instance)
        .map_err(map_oracle)?;
    let (completed, tour_cost, trace, work, budget_exhausted, dead_end) = match outcome {
        ExecutorOutcome::Completed { tour, trace, work } => {
            (true, Some(tour.cost), trace, work, false, false)
        }
        ExecutorOutcome::BudgetExhausted { trace, work, .. } => {
            (false, None, trace, work, true, false)
        }
        ExecutorOutcome::DeadEnd { trace, work, .. } => (false, None, trace, work, false, true),
        ExecutorOutcome::InvariantViolation { .. } => {
            return Err(PolicyEvaluationError::Execution);
        }
        ExecutorOutcome::EmergencyTimeout { .. } => {
            return Err(PolicyEvaluationError::Execution);
        }
    };
    validate_policy_records(instance, &trace, &records)?;
    let null = audit_null_differential(instance, &trace, evaluator)?;
    let replay =
        replay_decision_trace(instance, &trace).map_err(|_| PolicyEvaluationError::Execution)?;
    if completed && replay.final_state.selected_edges.0.len() != instance.city_count() {
        return Err(PolicyEvaluationError::Execution);
    }
    let regret = tour_cost.and_then(|cost| ExactRegret::new(cost, optimal_cost));
    let policy_bundle_hash = policy_run_hash(policy, problem, &trace, &records);
    Ok(PolicyRunResult {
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
        representation_work,
        cache_hits: records
            .iter()
            .map(|record| u64::from(record.cache_hits))
            .sum(),
        cache_misses: records
            .iter()
            .map(|record| u64::from(record.cache_misses))
            .sum(),
        tie_break_reliance: trace.tie_telemetry.tie_break_reliance_count,
        null_differential: null,
        trace_hash: trace.fingerprint,
        policy_bundle_hash,
    })
}

fn validate_policy_records(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    records: &[PolicyDecisionRecord],
) -> Result<(), PolicyEvaluationError> {
    if records.len() != trace.entries.len() {
        return Err(PolicyEvaluationError::Execution);
    }
    let mut state = crate::loomlab::atomic_metric::PartialTourState::initial(instance);
    for (entry, record) in trace.entries.iter().zip(records) {
        if record.state != state.semantic_fingerprint
            || record.plan.exact_consumed() != entry.quote
            || record.selection_preorder.selected_top_tier.as_ref()
                != entry
                    .action_preorder
                    .tiers
                    .first()
                    .ok_or(PolicyEvaluationError::Execution)?
                    .iter()
                    .map(|action| action.edge)
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .as_slice()
        {
            return Err(PolicyEvaluationError::Execution);
        }
        let action_set =
            admissible_actions(instance, &state).map_err(|_| PolicyEvaluationError::Execution)?;
        let selected = action_set
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(PolicyEvaluationError::Execution)?;
        let (next, delta) = apply_transition(instance, state, selected)
            .map_err(|_| PolicyEvaluationError::Execution)?;
        if delta != entry.delta {
            return Err(PolicyEvaluationError::Execution);
        }
        state = next;
    }
    Ok(())
}

fn audit_null_differential(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    evaluator: &impl OptimalCompletionEvaluator,
) -> Result<NullBaselineDifferential, PolicyEvaluationError> {
    let mut state = crate::loomlab::atomic_metric::PartialTourState::initial(instance);
    let mut differential = NullBaselineDifferential::default();
    for entry in trace.entries.iter() {
        let survivors = evaluator
            .count_surviving_optima(instance, &state)
            .map_err(map_oracle)?
            .ok_or(PolicyEvaluationError::Oracle)?;
        if survivors > 0 {
            let selected = evaluator
                .classify_action(instance, &state, entry.selected_action)
                .map_err(map_oracle)?;
            let null_action = entry
                .action_preorder
                .tiers
                .iter()
                .flatten()
                .map(|action| action.edge)
                .min()
                .ok_or(PolicyEvaluationError::Execution)?;
            let null = evaluator
                .classify_action(instance, &state, null_action)
                .map_err(map_oracle)?;
            match (selected.preserves_an_optimum(), null.preserves_an_optimum()) {
                (true, false) => differential.metric_only_preserves += 1,
                (false, true) => differential.null_only_preserves += 1,
                (true, true) => differential.both_preserve += 1,
                (false, false) => differential.neither_preserves += 1,
            }
            differential.decisions_changed_from_null +=
                u64::from(entry.selected_action != null_action);
        }
        let actions =
            admissible_actions(instance, &state).map_err(|_| PolicyEvaluationError::Execution)?;
        let selected = actions
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(PolicyEvaluationError::Execution)?;
        state = apply_transition(instance, state, selected)
            .map_err(|_| PolicyEvaluationError::Execution)?
            .0;
    }
    Ok(differential)
}

fn aggregate_policy(
    policy: DecisionPolicy,
    fingerprint: StablePolicyFingerprint,
    mut runs: Vec<PolicyRunResult>,
) -> Result<PolicyEvaluation, PolicyEvaluationError> {
    runs.sort_unstable_by_key(|run| (run.fold, run.problem));
    let fold_vec = (0..DISCOVERY_FOLD_COUNT)
        .map(|fold| {
            aggregate_fold(
                FoldId(fold as u8),
                runs.iter().filter(|run| run.fold == FoldId(fold as u8)),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let folds: [PolicyFoldResult; DISCOVERY_FOLD_COUNT] = fold_vec
        .try_into()
        .map_err(|_| PolicyEvaluationError::FoldManifest)?;
    let aggregate = aggregate_results(&folds, &runs)?;
    Ok(PolicyEvaluation {
        policy,
        policy_fingerprint: fingerprint,
        folds,
        aggregate,
        runs: runs.into_boxed_slice(),
    })
}

pub(crate) fn independently_reaggregate_policy(
    evaluation: &PolicyEvaluation,
) -> Result<PolicyEvaluation, PolicyEvaluationError> {
    aggregate_policy(
        evaluation.policy.clone(),
        evaluation.policy_fingerprint,
        evaluation.runs.to_vec(),
    )
}

fn aggregate_fold<'a>(
    fold: FoldId,
    runs: impl Iterator<Item = &'a PolicyRunResult>,
) -> Result<PolicyFoldResult, PolicyEvaluationError> {
    let runs = runs.collect::<Vec<_>>();
    let mut result = PolicyFoldResult {
        fold,
        instance_count: runs.len() as u32,
        exact_optimal_completions: 0,
        completed: 0,
        budget_exhausted: 0,
        dead_ends: 0,
        invariant_failures: 0,
        summed_exact_normalized_regret: aggregate_regrets(runs.iter().filter_map(|run| run.regret)),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        deterministic_work: WorkUnits(0),
        cache_hits: 0,
        cache_misses: 0,
        tie_break_reliance: 0,
        counterfactual_null: NullBaselineDifferential::default(),
        run_hashes: runs
            .iter()
            .map(|run| run.policy_bundle_hash)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        result_hash: StableFoldResultHash(semantic_identity(
            "loom.lab.atomic.policy-fold-result",
            "pending",
        )),
    };
    for run in runs {
        result.exact_optimal_completions += u32::from(run.optimal);
        result.completed += u32::from(run.completed);
        result.budget_exhausted += u32::from(run.budget_exhausted);
        result.dead_ends += u32::from(run.dead_end);
        result.deterministic_work.0 = checked_add(
            result.deterministic_work.0,
            run.work.deterministic_total().0,
        )?
        .checked_add(run.representation_work.0)
        .ok_or(PolicyEvaluationError::Overflow)?;
        result.cache_hits = checked_add(result.cache_hits, run.cache_hits)?;
        result.cache_misses = checked_add(result.cache_misses, run.cache_misses)?;
        result.tie_break_reliance = checked_add(result.tie_break_reliance, run.tie_break_reliance)?;
        merge_null(&mut result.counterfactual_null, run.null_differential)?;
    }
    result.result_hash = fold_result_hash(&result);
    Ok(result)
}

fn aggregate_results(
    folds: &[PolicyFoldResult; 4],
    runs: &[PolicyRunResult],
) -> Result<PolicyAggregateResult, PolicyEvaluationError> {
    let mut result = PolicyAggregateResult {
        exact_optimal_completions: folds
            .iter()
            .map(|fold| fold.exact_optimal_completions)
            .sum(),
        minimum_fold_optimal_completions: folds
            .iter()
            .map(|fold| fold.exact_optimal_completions)
            .min()
            .unwrap_or(0),
        completed: folds.iter().map(|fold| fold.completed).sum(),
        budget_exhausted: folds.iter().map(|fold| fold.budget_exhausted).sum(),
        dead_ends: folds.iter().map(|fold| fold.dead_ends).sum(),
        invariant_failures: 0,
        summed_exact_normalized_regret: aggregate_regrets(runs.iter().filter_map(|run| run.regret)),
        maximum_regret: maximum_regret(runs.iter().filter_map(|run| run.regret)),
        worst_fold_maximum_regret: maximum_regret(
            folds.iter().filter_map(|fold| fold.maximum_regret),
        ),
        deterministic_work: WorkUnits(folds.iter().map(|fold| fold.deterministic_work.0).sum()),
        cache_hits: folds.iter().map(|fold| fold.cache_hits).sum(),
        cache_misses: folds.iter().map(|fold| fold.cache_misses).sum(),
        tie_break_reliance: folds.iter().map(|fold| fold.tie_break_reliance).sum(),
        counterfactual_null: NullBaselineDifferential::default(),
        aggregate_hash: StableAggregateResultHash(semantic_identity(
            "loom.lab.atomic.policy-aggregate-result",
            "pending",
        )),
    };
    for fold in folds {
        merge_null(&mut result.counterfactual_null, fold.counterfactual_null)?;
    }
    result.aggregate_hash = aggregate_result_hash(&result);
    Ok(result)
}

fn aggregate_regrets(regrets: impl Iterator<Item = ExactRegret>) -> DynamicExactRegretAggregate {
    crate::loomlab::experiment::aggregate_exact_regrets(regrets)
}

fn maximum_regret(regrets: impl Iterator<Item = ExactRegret>) -> Option<ExactRegret> {
    regrets.max_by(|left, right| left.cmp_value(*right))
}

fn merge_null(
    target: &mut NullBaselineDifferential,
    source: NullBaselineDifferential,
) -> Result<(), PolicyEvaluationError> {
    target.metric_only_preserves =
        checked_add(target.metric_only_preserves, source.metric_only_preserves)?;
    target.null_only_preserves =
        checked_add(target.null_only_preserves, source.null_only_preserves)?;
    target.both_preserve = checked_add(target.both_preserve, source.both_preserve)?;
    target.neither_preserves = checked_add(target.neither_preserves, source.neither_preserves)?;
    target.decisions_changed_from_null = checked_add(
        target.decisions_changed_from_null,
        source.decisions_changed_from_null,
    )?;
    Ok(())
}

fn policy_run_hash(
    policy: &DecisionPolicy,
    problem: StableProblemHash,
    trace: &DecisionTrace,
    records: &[PolicyDecisionRecord],
) -> StableFoldResultHash {
    let mut hash = writer("loom.lab.atomic.policy-run-v1");
    policy
        .fingerprint()
        .expect("validated policy")
        .0
        .write_canonical(&mut hash);
    problem.0.write_canonical(&mut hash);
    trace.fingerprint.0.write_canonical(&mut hash);
    for record in records {
        record.state.0.write_canonical(&mut hash);
        if let Some(bundle) = record.primary_bundle {
            bundle.0.write_canonical(&mut hash);
        }
        if let Some(bundle) = record.secondary_bundle {
            bundle.0.write_canonical(&mut hash);
        }
    }
    StableFoldResultHash(hash.finish())
}

fn fold_result_hash(result: &PolicyFoldResult) -> StableFoldResultHash {
    let mut hash = writer("loom.lab.atomic.policy-fold-result-v1");
    hash.write_u8(result.fold.0);
    hash.write_u32(result.exact_optimal_completions);
    hash.write_u32(result.completed);
    hash.write_str(&result.summed_exact_normalized_regret.numerator_hex);
    hash.write_str(&result.summed_exact_normalized_regret.denominator_hex);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.tie_break_reliance);
    for run in result.run_hashes.iter() {
        run.0.write_canonical(&mut hash);
    }
    StableFoldResultHash(hash.finish())
}

fn aggregate_result_hash(result: &PolicyAggregateResult) -> StableAggregateResultHash {
    let mut hash = writer("loom.lab.atomic.policy-aggregate-result-v1");
    hash.write_u32(result.exact_optimal_completions);
    hash.write_u32(result.minimum_fold_optimal_completions);
    hash.write_str(&result.summed_exact_normalized_regret.numerator_hex);
    hash.write_str(&result.summed_exact_normalized_regret.denominator_hex);
    hash.write_u64(result.deterministic_work.0);
    hash.write_u64(result.tie_break_reliance);
    StableAggregateResultHash(hash.finish())
}

fn checked_add(left: u64, right: u64) -> Result<u64, PolicyEvaluationError> {
    left.checked_add(right)
        .ok_or(PolicyEvaluationError::Overflow)
}
fn map_oracle(_: OracleEvaluationError) -> PolicyEvaluationError {
    PolicyEvaluationError::Oracle
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{AtomicMetricKey, MetricDirection};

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
    fn structural_v2_folds_are_exactly_stratified_and_byte_stable() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let first = build_discovery_fold_manifest(&config).unwrap();
        let second = build_discovery_fold_manifest(&config).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.assignments.len(), 200);
        assert_eq!(
            first
                .assignments
                .iter()
                .filter(|assignment| assignment.fold == FoldId(0))
                .count(),
            50
        );
    }

    #[test]
    fn fold_evaluation_uses_discovery_only_and_replays_every_policy_trace() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let weight = MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        );
        let mst = MetricTerm::new(
            AtomicMetricKey::SelectedMstPathHopCount,
            MetricDirection::Minimize,
        );
        let policies = [
            DecisionPolicy::AllTied,
            DecisionPolicy::Single { term: weight },
            DecisionPolicy::Lexicographic2 {
                primary: weight,
                secondary: mst,
            },
        ];
        let (_, evaluations) = evaluate_bounded_policies(&config, budget(), &policies).unwrap();
        assert_eq!(evaluations.len(), 3);
        assert!(
            evaluations
                .iter()
                .all(|evaluation| evaluation.aggregate.completed == 200)
        );
        assert!(evaluations.iter().all(|evaluation| {
            evaluation
                .folds
                .iter()
                .all(|fold| fold.instance_count == 50)
        }));
    }

    #[test]
    fn non_structural_or_non_discovery_b3_input_fails_closed() {
        assert!(matches!(
            build_discovery_fold_manifest(&TspCorpusConfig::ci_smoke()),
            Err(PolicyEvaluationError::Corpus)
        ));
    }
}
