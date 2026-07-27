use crate::loomlab::atomic_metric::{
    DecisionPolicy, ExecutorBudget, all_bounded_policies, metric_registry_fingerprint,
};
use crate::loomlab::experiment::{
    DiscoveryFoldManifest, DynamicExactRegretAggregate, FoldId, PolicyAggregateResult,
    PolicyEvaluation, PolicyEvaluationError, PolicyFoldResult, aggregate_exact_regrets,
    compare_exact_regret_aggregates, evaluate_bounded_policies, evaluate_complete_bounded_grammar,
    independently_reaggregate_policy,
};
use crate::loomlab::fingerprint::{
    StableAggregateResultHash, StableCorpusHash, StableExecutorSemanticsId, StableFoldManifestHash,
    StableFoldResultHash, StableMetricRegistryFingerprint, StablePolicyEvaluationCertificateHash,
    StablePolicyFingerprint, StablePolicyReportHash, StableWorkContractId, semantic_identity,
    writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::TspCorpusConfig;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ObservedRankingEquivalenceClass {
    pub representative: StablePolicyFingerprint,
    pub members: Box<[StablePolicyFingerprint]>,
    pub states_observed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyParetoPoint {
    pub policy: StablePolicyFingerprint,
    pub optimal_completions: u32,
    pub summed_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub tie_break_reliance: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B3Frontiers {
    pub exploratory_aggregate: Box<[PolicyParetoPoint]>,
    pub frozen_robust: Box<[PolicyParetoPoint]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicySelectionProfile {
    QualityFirst,
    WorkFirst,
    LowTieReliance,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProfileSelection {
    pub profile: PolicySelectionProfile,
    pub policy: Option<StablePolicyFingerprint>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrossFoldRobustness {
    pub policy: StablePolicyFingerprint,
    pub leave_one_fold_out_single_baselines: [StablePolicyFingerprint; 4],
    pub folds_beating_single: u8,
    pub folds_losing_to_single: u8,
    pub folds_beating_all_tied: u8,
    pub folds_losing_to_all_tied: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyEvaluationSummary {
    pub policy: DecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub folds: [PolicyFoldResult; 4],
    pub aggregate: PolicyAggregateResult,
    pub robustness: CrossFoldRobustness,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyEvaluationCertificate {
    pub schema_version: u32,
    pub policy: DecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub metric_registry_fingerprint: StableMetricRegistryFingerprint,
    pub discovery_corpus_hash: StableCorpusHash,
    pub fold_manifest_hash: StableFoldManifestHash,
    pub executor_semantics_id: StableExecutorSemanticsId,
    pub work_contract_id: StableWorkContractId,
    pub fold_result_hashes: [StableFoldResultHash; 4],
    pub aggregate_result_hash: StableAggregateResultHash,
    pub certificate_hash: StablePolicyEvaluationCertificateHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum B3ReviewOutcome {
    RobustPairImprovesEverySingle,
    AggregatePairImprovementIsFoldUnstable,
    NoPairImprovesBestSingle,
    SupportSignalWithoutTourImprovement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B3PolicyReport {
    pub schema_version: u32,
    pub candidate_count: u32,
    pub fold_manifest: DiscoveryFoldManifest,
    pub observed_single_equivalence: Box<[ObservedRankingEquivalenceClass]>,
    pub evaluations: Box<[PolicyEvaluationSummary]>,
    pub frontiers: B3Frontiers,
    pub profile_selections: [ProfileSelection; 3],
    pub advance_candidates: Box<[StablePolicyFingerprint]>,
    pub certificates: Box<[PolicyEvaluationCertificate]>,
    pub review_outcome: B3ReviewOutcome,
    pub report_hash: StablePolicyReportHash,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PolicyCertificateError {
    #[error("policy certificate identity or grammar mismatch")]
    Policy,
    #[error("policy certificate corpus or fold mismatch")]
    Fold,
    #[error("policy certificate result mismatch")]
    Result,
    #[error("policy frontier claim is invalid")]
    Frontier,
    #[error("independent policy replay failed")]
    Replay,
}

pub fn executor_semantics_id() -> StableExecutorSemanticsId {
    StableExecutorSemanticsId(semantic_identity(
        "loom.lab.atomic.executor-semantics",
        "single-trajectory-no-pruning-canonical-tiebreak-v1",
    ))
}

pub fn work_contract_id() -> StableWorkContractId {
    StableWorkContractId(semantic_identity(
        "loom.lab.atomic.work-contract",
        "staged-exact-quote-actual-transaction-v1",
    ))
}

/// Implements `impl:LAB-ATOMIC-POLICY-CERTIFICATE`.
pub fn policy_evaluation_certificate(
    evaluation: &PolicyEvaluation,
    manifest: &DiscoveryFoldManifest,
) -> PolicyEvaluationCertificate {
    let mut certificate = PolicyEvaluationCertificate {
        schema_version: 1,
        policy: evaluation.policy.clone(),
        policy_fingerprint: evaluation.policy_fingerprint,
        metric_registry_fingerprint: metric_registry_fingerprint(),
        discovery_corpus_hash: manifest.discovery_corpus_hash,
        fold_manifest_hash: manifest.manifest_hash,
        executor_semantics_id: executor_semantics_id(),
        work_contract_id: work_contract_id(),
        fold_result_hashes: std::array::from_fn(|index| evaluation.folds[index].result_hash),
        aggregate_result_hash: evaluation.aggregate.aggregate_hash,
        certificate_hash: StablePolicyEvaluationCertificateHash(semantic_identity(
            "loom.lab.atomic.policy-evaluation-certificate",
            "pending",
        )),
    };
    certificate.certificate_hash = certificate_hash(&certificate);
    certificate
}

/// Independent structural checker. It reaggregates every run rather than
/// trusting recorded fold or aggregate values.
pub fn check_policy_evaluation_certificate(
    certificate: &PolicyEvaluationCertificate,
    evaluation: &PolicyEvaluation,
    manifest: &DiscoveryFoldManifest,
) -> Result<(), PolicyCertificateError> {
    evaluation
        .policy
        .validate()
        .map_err(|_| PolicyCertificateError::Policy)?;
    if evaluation
        .policy
        .fingerprint()
        .map_err(|_| PolicyCertificateError::Policy)?
        != evaluation.policy_fingerprint
        || certificate.policy != evaluation.policy
        || certificate.policy_fingerprint != evaluation.policy_fingerprint
        || certificate.metric_registry_fingerprint != metric_registry_fingerprint()
        || certificate.executor_semantics_id != executor_semantics_id()
        || certificate.work_contract_id != work_contract_id()
        || certificate.certificate_hash != certificate_hash(certificate)
    {
        return Err(PolicyCertificateError::Policy);
    }
    if certificate.discovery_corpus_hash != manifest.discovery_corpus_hash
        || certificate.fold_manifest_hash != manifest.manifest_hash
        || evaluation
            .runs
            .iter()
            .any(|run| manifest.fold_for(run.problem) != Some(run.fold))
    {
        return Err(PolicyCertificateError::Fold);
    }
    let rebuilt =
        independently_reaggregate_policy(evaluation).map_err(|_| PolicyCertificateError::Result)?;
    if rebuilt.folds != evaluation.folds
        || rebuilt.aggregate != evaluation.aggregate
        || certificate.fold_result_hashes
            != std::array::from_fn(|index| evaluation.folds[index].result_hash)
        || certificate.aggregate_result_hash != evaluation.aggregate.aggregate_hash
    {
        return Err(PolicyCertificateError::Result);
    }
    Ok(())
}

/// Reexecutes the policy through the discovery-only evaluator, thereby
/// independently replaying decision traces and metric bundle contracts.
pub fn verify_certificate_by_reexecution(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    certificate: &PolicyEvaluationCertificate,
) -> Result<(), PolicyCertificateError> {
    let (manifest, evaluations) =
        evaluate_bounded_policies(config, budget, std::slice::from_ref(&certificate.policy))
            .map_err(|_| PolicyCertificateError::Replay)?;
    let evaluation = evaluations.first().ok_or(PolicyCertificateError::Replay)?;
    check_policy_evaluation_certificate(certificate, evaluation, &manifest)
}

/// Implements `impl:LAB-ATOMIC-POLICY-FRONTIER`.
pub fn build_b3_policy_report(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<B3PolicyReport, PolicyEvaluationError> {
    let (manifest, evaluations) = evaluate_complete_bounded_grammar(config, budget)?;
    build_b3_policy_report_from_evaluations(manifest, evaluations)
}

pub fn build_b3_policy_report_from_evaluations(
    manifest: DiscoveryFoldManifest,
    evaluations: Box<[PolicyEvaluation]>,
) -> Result<B3PolicyReport, PolicyEvaluationError> {
    if evaluations.len() != all_bounded_policies().len() {
        return Err(PolicyEvaluationError::Policy);
    }
    let all_tied = evaluations
        .iter()
        .find(|evaluation| matches!(evaluation.policy, DecisionPolicy::AllTied))
        .ok_or(PolicyEvaluationError::Policy)?;
    let singles = evaluations
        .iter()
        .filter(|evaluation| matches!(evaluation.policy, DecisionPolicy::Single { .. }))
        .collect::<Vec<_>>();
    let loo = std::array::from_fn(|held_out| {
        select_best_single(&singles, Some(FoldId(held_out as u8))).policy_fingerprint
    });
    let robustness = evaluations
        .iter()
        .map(|evaluation| cross_fold_robustness(evaluation, all_tied, &evaluations, loo))
        .collect::<BTreeMap<_, _>>();
    let exploratory_evaluations = pareto_evaluations(&evaluations);
    let frozen_evaluations = exploratory_evaluations
        .iter()
        .copied()
        .filter(|evaluation| robust_against_baselines(evaluation, all_tied, &evaluations, loo))
        .collect::<Vec<_>>();
    let frontiers = B3Frontiers {
        exploratory_aggregate: exploratory_evaluations
            .iter()
            .map(|evaluation| pareto_point(evaluation))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        frozen_robust: frozen_evaluations
            .iter()
            .map(|evaluation| pareto_point(evaluation))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    let quality = select_profile(&frozen_evaluations, PolicySelectionProfile::QualityFirst);
    let work = select_profile(&frozen_evaluations, PolicySelectionProfile::WorkFirst);
    let low_tie = select_profile(&frozen_evaluations, PolicySelectionProfile::LowTieReliance);
    let profile_selections = [
        ProfileSelection {
            profile: PolicySelectionProfile::QualityFirst,
            policy: quality.map(|evaluation| evaluation.policy_fingerprint),
        },
        ProfileSelection {
            profile: PolicySelectionProfile::WorkFirst,
            policy: work.map(|evaluation| evaluation.policy_fingerprint),
        },
        ProfileSelection {
            profile: PolicySelectionProfile::LowTieReliance,
            policy: low_tie.map(|evaluation| evaluation.policy_fingerprint),
        },
    ];
    let mut advance = profile_selections
        .iter()
        .filter_map(|selection| selection.policy)
        .collect::<Vec<_>>();
    for evaluation in &frozen_evaluations {
        if advance.len() == 4 {
            break;
        }
        if !advance.contains(&evaluation.policy_fingerprint) {
            advance.push(evaluation.policy_fingerprint);
        }
    }
    let equivalence = observed_single_equivalence(&singles);
    let certificates = evaluations
        .iter()
        .map(|evaluation| policy_evaluation_certificate(evaluation, &manifest))
        .collect::<Vec<_>>();
    for (certificate, evaluation) in certificates.iter().zip(evaluations.iter()) {
        check_policy_evaluation_certificate(certificate, evaluation, &manifest)
            .map_err(|_| PolicyEvaluationError::Execution)?;
    }
    let review_outcome = classify_outcome(&evaluations, &frozen_evaluations, &singles);
    let summaries = evaluations
        .iter()
        .map(|evaluation| PolicyEvaluationSummary {
            policy: evaluation.policy.clone(),
            policy_fingerprint: evaluation.policy_fingerprint,
            folds: evaluation.folds.clone(),
            aggregate: evaluation.aggregate.clone(),
            robustness: robustness[&evaluation.policy_fingerprint].clone(),
        })
        .collect::<Vec<_>>();
    let mut report = B3PolicyReport {
        schema_version: 1,
        candidate_count: evaluations.len() as u32,
        fold_manifest: manifest,
        observed_single_equivalence: equivalence.into_boxed_slice(),
        evaluations: summaries.into_boxed_slice(),
        frontiers,
        profile_selections,
        advance_candidates: advance.into_boxed_slice(),
        certificates: certificates.into_boxed_slice(),
        review_outcome,
        report_hash: StablePolicyReportHash(semantic_identity(
            "loom.lab.atomic.b3-policy-report",
            "pending",
        )),
    };
    check_b3_frontiers(&report).map_err(|_| PolicyEvaluationError::Execution)?;
    report.report_hash = report_hash(&report)?;
    Ok(report)
}

pub fn check_b3_frontiers(report: &B3PolicyReport) -> Result<(), PolicyCertificateError> {
    let summaries = report
        .evaluations
        .iter()
        .map(|summary| (summary.policy_fingerprint, summary))
        .collect::<BTreeMap<_, _>>();
    let exploratory = report
        .frontiers
        .exploratory_aggregate
        .iter()
        .map(|point| point.policy)
        .collect::<BTreeSet<_>>();
    for summary in report.evaluations.iter() {
        let dominated = report.evaluations.iter().any(|other| {
            other.policy_fingerprint != summary.policy_fingerprint
                && dominates_summary(other, summary)
        });
        if exploratory.contains(&summary.policy_fingerprint) == dominated {
            return Err(PolicyCertificateError::Frontier);
        }
    }
    for point in report.frontiers.frozen_robust.iter() {
        let summary = summaries
            .get(&point.policy)
            .ok_or(PolicyCertificateError::Frontier)?;
        if !exploratory.contains(&point.policy)
            || summary.robustness.folds_losing_to_all_tied != 0
            || summary.robustness.folds_losing_to_single != 0
        {
            return Err(PolicyCertificateError::Frontier);
        }
    }
    let frozen = report
        .frontiers
        .frozen_robust
        .iter()
        .map(|point| point.policy)
        .collect::<BTreeSet<_>>();
    if report
        .profile_selections
        .iter()
        .filter_map(|selection| selection.policy)
        .any(|policy| !frozen.contains(&policy))
        || report
            .advance_candidates
            .iter()
            .any(|policy| !frozen.contains(policy))
    {
        return Err(PolicyCertificateError::Frontier);
    }
    Ok(())
}

fn dominates_summary(left: &PolicyEvaluationSummary, right: &PolicyEvaluationSummary) -> bool {
    let regret = compare_exact_regret_aggregates(
        &left.aggregate.summed_exact_normalized_regret,
        &right.aggregate.summed_exact_normalized_regret,
    );
    let maximum = compare_optional_regret(
        left.aggregate.maximum_regret,
        right.aggregate.maximum_regret,
    );
    let no_worse = left.aggregate.exact_optimal_completions
        >= right.aggregate.exact_optimal_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.aggregate.deterministic_work.0 <= right.aggregate.deterministic_work.0
        && left.aggregate.tie_break_reliance <= right.aggregate.tie_break_reliance;
    let strict = left.aggregate.exact_optimal_completions
        > right.aggregate.exact_optimal_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.aggregate.deterministic_work.0 < right.aggregate.deterministic_work.0
        || left.aggregate.tie_break_reliance < right.aggregate.tie_break_reliance;
    no_worse && strict
}

fn observed_single_equivalence(
    singles: &[&PolicyEvaluation],
) -> Vec<ObservedRankingEquivalenceClass> {
    let mut groups = BTreeMap::<
        Box<[crate::loomlab::fingerprint::StableDecisionTraceFingerprint]>,
        Vec<&PolicyEvaluation>,
    >::new();
    for evaluation in singles {
        groups
            .entry(
                evaluation
                    .runs
                    .iter()
                    .map(|run| run.trace_hash)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )
            .or_default()
            .push(*evaluation);
    }
    let mut classes = groups
        .into_values()
        .map(|mut members| {
            members.sort_by(|left, right| {
                left.aggregate
                    .deterministic_work
                    .0
                    .cmp(&right.aggregate.deterministic_work.0)
                    .then_with(|| left.policy_fingerprint.cmp(&right.policy_fingerprint))
            });
            ObservedRankingEquivalenceClass {
                representative: members[0].policy_fingerprint,
                members: members
                    .iter()
                    .map(|evaluation| evaluation.policy_fingerprint)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                states_observed: members[0]
                    .runs
                    .iter()
                    .map(|run| run.work.states_expanded)
                    .sum(),
            }
        })
        .collect::<Vec<_>>();
    classes.sort_unstable_by_key(|class| class.representative);
    classes
}

fn pareto_evaluations(evaluations: &[PolicyEvaluation]) -> Vec<&PolicyEvaluation> {
    evaluations
        .iter()
        .filter(|candidate| {
            !evaluations.iter().any(|other| {
                other.policy_fingerprint != candidate.policy_fingerprint
                    && dominates_aggregate(other, candidate)
            })
        })
        .collect()
}

fn dominates_aggregate(left: &PolicyEvaluation, right: &PolicyEvaluation) -> bool {
    let regret = compare_exact_regret_aggregates(
        &left.aggregate.summed_exact_normalized_regret,
        &right.aggregate.summed_exact_normalized_regret,
    );
    let maximum = compare_optional_regret(
        left.aggregate.maximum_regret,
        right.aggregate.maximum_regret,
    );
    let no_worse = left.aggregate.exact_optimal_completions
        >= right.aggregate.exact_optimal_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.aggregate.deterministic_work.0 <= right.aggregate.deterministic_work.0
        && left.aggregate.tie_break_reliance <= right.aggregate.tie_break_reliance;
    let strict = left.aggregate.exact_optimal_completions
        > right.aggregate.exact_optimal_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.aggregate.deterministic_work.0 < right.aggregate.deterministic_work.0
        || left.aggregate.tie_break_reliance < right.aggregate.tie_break_reliance;
    no_worse && strict
}

fn dominates_fold(left: &PolicyFoldResult, right: &PolicyFoldResult) -> bool {
    let regret = compare_exact_regret_aggregates(
        &left.summed_exact_normalized_regret,
        &right.summed_exact_normalized_regret,
    );
    let maximum = compare_optional_regret(left.maximum_regret, right.maximum_regret);
    let no_worse = left.exact_optimal_completions >= right.exact_optimal_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.deterministic_work.0 <= right.deterministic_work.0
        && left.tie_break_reliance <= right.tie_break_reliance;
    let strict = left.exact_optimal_completions > right.exact_optimal_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.deterministic_work.0 < right.deterministic_work.0
        || left.tie_break_reliance < right.tie_break_reliance;
    no_worse && strict
}

fn select_best_single<'a>(
    singles: &[&'a PolicyEvaluation],
    held_out: Option<FoldId>,
) -> &'a PolicyEvaluation {
    singles
        .iter()
        .copied()
        .min_by(|left, right| quality_training_cmp(left, right, held_out))
        .expect("single policies")
}

fn quality_training_cmp(
    left: &PolicyEvaluation,
    right: &PolicyEvaluation,
    held_out: Option<FoldId>,
) -> Ordering {
    let left_folds = left
        .folds
        .iter()
        .filter(|fold| Some(fold.fold) != held_out)
        .collect::<Vec<_>>();
    let right_folds = right
        .folds
        .iter()
        .filter(|fold| Some(fold.fold) != held_out)
        .collect::<Vec<_>>();
    let left_min = left_folds
        .iter()
        .map(|fold| fold.exact_optimal_completions)
        .min()
        .unwrap_or(0);
    let right_min = right_folds
        .iter()
        .map(|fold| fold.exact_optimal_completions)
        .min()
        .unwrap_or(0);
    let left_total: u32 = left_folds
        .iter()
        .map(|fold| fold.exact_optimal_completions)
        .sum();
    let right_total: u32 = right_folds
        .iter()
        .map(|fold| fold.exact_optimal_completions)
        .sum();
    let left_regret = aggregate_exact_regrets(
        left.runs
            .iter()
            .filter(|run| Some(run.fold) != held_out)
            .filter_map(|run| run.regret),
    );
    let right_regret = aggregate_exact_regrets(
        right
            .runs
            .iter()
            .filter(|run| Some(run.fold) != held_out)
            .filter_map(|run| run.regret),
    );
    let left_max = maximum_regret(left_folds.iter().filter_map(|fold| fold.maximum_regret));
    let right_max = maximum_regret(right_folds.iter().filter_map(|fold| fold.maximum_regret));
    right_min
        .cmp(&left_min)
        .then_with(|| right_total.cmp(&left_total))
        .then_with(|| compare_optional_regret(left_max, right_max))
        .then_with(|| compare_exact_regret_aggregates(&left_regret, &right_regret))
        .then_with(|| {
            left_folds
                .iter()
                .map(|fold| fold.deterministic_work.0)
                .sum::<u64>()
                .cmp(
                    &right_folds
                        .iter()
                        .map(|fold| fold.deterministic_work.0)
                        .sum(),
                )
        })
        .then_with(|| {
            left_folds
                .iter()
                .map(|fold| fold.tie_break_reliance)
                .sum::<u64>()
                .cmp(&right_folds.iter().map(|fold| fold.tie_break_reliance).sum())
        })
        .then_with(|| left.policy_fingerprint.cmp(&right.policy_fingerprint))
}

fn robust_against_baselines(
    candidate: &PolicyEvaluation,
    all_tied: &PolicyEvaluation,
    evaluations: &[PolicyEvaluation],
    loo: [StablePolicyFingerprint; 4],
) -> bool {
    (0..4).all(|fold| {
        let single = evaluations
            .iter()
            .find(|evaluation| evaluation.policy_fingerprint == loo[fold])
            .expect("LOO single");
        !dominates_fold(&all_tied.folds[fold], &candidate.folds[fold])
            && !dominates_fold(&single.folds[fold], &candidate.folds[fold])
    })
}

fn cross_fold_robustness(
    candidate: &PolicyEvaluation,
    all_tied: &PolicyEvaluation,
    evaluations: &[PolicyEvaluation],
    loo: [StablePolicyFingerprint; 4],
) -> (StablePolicyFingerprint, CrossFoldRobustness) {
    let mut result = CrossFoldRobustness {
        policy: candidate.policy_fingerprint,
        leave_one_fold_out_single_baselines: loo,
        folds_beating_single: 0,
        folds_losing_to_single: 0,
        folds_beating_all_tied: 0,
        folds_losing_to_all_tied: 0,
    };
    for fold in 0..4 {
        let single = evaluations
            .iter()
            .find(|evaluation| evaluation.policy_fingerprint == loo[fold])
            .expect("LOO single");
        result.folds_beating_single +=
            u8::from(dominates_fold(&candidate.folds[fold], &single.folds[fold]));
        result.folds_losing_to_single +=
            u8::from(dominates_fold(&single.folds[fold], &candidate.folds[fold]));
        result.folds_beating_all_tied += u8::from(dominates_fold(
            &candidate.folds[fold],
            &all_tied.folds[fold],
        ));
        result.folds_losing_to_all_tied += u8::from(dominates_fold(
            &all_tied.folds[fold],
            &candidate.folds[fold],
        ));
    }
    (candidate.policy_fingerprint, result)
}

fn select_profile<'a>(
    frontier: &[&'a PolicyEvaluation],
    profile: PolicySelectionProfile,
) -> Option<&'a PolicyEvaluation> {
    frontier
        .iter()
        .copied()
        .min_by(|left, right| match profile {
            PolicySelectionProfile::QualityFirst => quality_training_cmp(left, right, None),
            PolicySelectionProfile::WorkFirst => left
                .aggregate
                .deterministic_work
                .0
                .cmp(&right.aggregate.deterministic_work.0)
                .then_with(|| quality_training_cmp(left, right, None)),
            PolicySelectionProfile::LowTieReliance => left
                .aggregate
                .tie_break_reliance
                .cmp(&right.aggregate.tie_break_reliance)
                .then_with(|| quality_training_cmp(left, right, None)),
        })
}

fn classify_outcome(
    evaluations: &[PolicyEvaluation],
    frozen: &[&PolicyEvaluation],
    singles: &[&PolicyEvaluation],
) -> B3ReviewOutcome {
    let best_single = select_best_single(singles, None);
    let aggregate_pair_better = evaluations
        .iter()
        .filter(|evaluation| matches!(evaluation.policy, DecisionPolicy::Lexicographic2 { .. }))
        .any(|pair| quality_training_cmp(pair, best_single, None).is_lt());
    let robust_pair = frozen
        .iter()
        .copied()
        .filter(|evaluation| matches!(evaluation.policy, DecisionPolicy::Lexicographic2 { .. }))
        .any(|pair| {
            singles
                .iter()
                .all(|single| quality_training_cmp(pair, single, None).is_lt())
                && (0..4).all(|fold| {
                    singles.iter().all(|single| {
                        !quality_fold_cmp(&pair.folds[fold], &single.folds[fold]).is_gt()
                    })
                })
        });
    if robust_pair {
        B3ReviewOutcome::RobustPairImprovesEverySingle
    } else if aggregate_pair_better {
        B3ReviewOutcome::AggregatePairImprovementIsFoldUnstable
    } else if best_single
        .aggregate
        .counterfactual_null
        .metric_only_preserves
        > 0
    {
        B3ReviewOutcome::NoPairImprovesBestSingle
    } else {
        B3ReviewOutcome::SupportSignalWithoutTourImprovement
    }
}

fn quality_fold_cmp(left: &PolicyFoldResult, right: &PolicyFoldResult) -> Ordering {
    right
        .exact_optimal_completions
        .cmp(&left.exact_optimal_completions)
        .then_with(|| compare_optional_regret(left.maximum_regret, right.maximum_regret))
        .then_with(|| {
            compare_exact_regret_aggregates(
                &left.summed_exact_normalized_regret,
                &right.summed_exact_normalized_regret,
            )
        })
        .then_with(|| left.deterministic_work.0.cmp(&right.deterministic_work.0))
        .then_with(|| left.tie_break_reliance.cmp(&right.tie_break_reliance))
}

fn pareto_point(evaluation: &PolicyEvaluation) -> PolicyParetoPoint {
    PolicyParetoPoint {
        policy: evaluation.policy_fingerprint,
        optimal_completions: evaluation.aggregate.exact_optimal_completions,
        summed_regret: evaluation.aggregate.summed_exact_normalized_regret.clone(),
        maximum_regret: evaluation.aggregate.maximum_regret,
        deterministic_work: evaluation.aggregate.deterministic_work,
        tie_break_reliance: evaluation.aggregate.tie_break_reliance,
    }
}

fn maximum_regret(regrets: impl Iterator<Item = ExactRegret>) -> Option<ExactRegret> {
    regrets.max_by(|left, right| left.cmp_value(*right))
}
fn compare_optional_regret(left: Option<ExactRegret>, right: Option<ExactRegret>) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => left.cmp_value(right),
        (None, None) => Ordering::Equal,
        // A missing regret means the run did not complete, so it is never
        // preferable to an exact regret from a completed run.
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
    }
}

fn certificate_hash(
    certificate: &PolicyEvaluationCertificate,
) -> StablePolicyEvaluationCertificateHash {
    let mut hash = writer("loom.lab.atomic.policy-evaluation-certificate-v1");
    hash.write_u32(certificate.schema_version);
    certificate.policy_fingerprint.0.write_canonical(&mut hash);
    certificate
        .metric_registry_fingerprint
        .0
        .write_canonical(&mut hash);
    certificate
        .discovery_corpus_hash
        .0
        .write_canonical(&mut hash);
    certificate.fold_manifest_hash.0.write_canonical(&mut hash);
    certificate
        .executor_semantics_id
        .0
        .write_canonical(&mut hash);
    certificate.work_contract_id.0.write_canonical(&mut hash);
    for fold in certificate.fold_result_hashes {
        fold.0.write_canonical(&mut hash);
    }
    certificate
        .aggregate_result_hash
        .0
        .write_canonical(&mut hash);
    StablePolicyEvaluationCertificateHash(hash.finish())
}

fn report_hash(report: &B3PolicyReport) -> Result<StablePolicyReportHash, PolicyEvaluationError> {
    let bytes = serde_json::to_vec(report).map_err(|_| PolicyEvaluationError::Execution)?;
    let mut hash = writer("loom.lab.atomic.b3-policy-report-v1");
    hash.write_u64(bytes.len() as u64);
    hash.write_str(std::str::from_utf8(&bytes).map_err(|_| PolicyEvaluationError::Execution)?);
    Ok(StablePolicyReportHash(hash.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{AtomicMetricKey, MetricDirection, MetricTerm};

    fn budget() -> ExecutorBudget {
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 10_000_000,
            max_metric_work: WorkUnits(1_000_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }

    fn sample_policies() -> [DecisionPolicy; 3] {
        let weight = MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        );
        let mst = MetricTerm::new(
            AtomicMetricKey::SelectedMstPathHopCount,
            MetricDirection::Minimize,
        );
        [
            DecisionPolicy::AllTied,
            DecisionPolicy::Single { term: weight },
            DecisionPolicy::Lexicographic2 {
                primary: weight,
                secondary: mst,
            },
        ]
    }

    #[test]
    fn policy_certificate_reaggregates_and_reexecutes_independently() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let (manifest, evaluations) =
            evaluate_bounded_policies(&config, budget(), &sample_policies()[..1]).unwrap();
        let certificate = policy_evaluation_certificate(&evaluations[0], &manifest);
        check_policy_evaluation_certificate(&certificate, &evaluations[0], &manifest).unwrap();
        verify_certificate_by_reexecution(&config, budget(), &certificate).unwrap();
    }

    #[test]
    fn certificate_tampering_fails_closed() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let (manifest, evaluations) =
            evaluate_bounded_policies(&config, budget(), &sample_policies()[..1]).unwrap();
        let mut certificate = policy_evaluation_certificate(&evaluations[0], &manifest);
        certificate.aggregate_result_hash =
            StableAggregateResultHash(semantic_identity("tamper", "result"));
        assert!(
            check_policy_evaluation_certificate(&certificate, &evaluations[0], &manifest).is_err()
        );
        let mut policy_tamper = policy_evaluation_certificate(&evaluations[0], &manifest);
        policy_tamper.policy = sample_policies()[1].clone();
        assert!(
            check_policy_evaluation_certificate(&policy_tamper, &evaluations[0], &manifest)
                .is_err()
        );
        let mut fold_tamper = policy_evaluation_certificate(&evaluations[0], &manifest);
        fold_tamper.fold_manifest_hash =
            StableFoldManifestHash(semantic_identity("tamper", "fold"));
        assert!(
            check_policy_evaluation_certificate(&fold_tamper, &evaluations[0], &manifest).is_err()
        );
        let mut assignment_tamper = manifest.clone();
        assignment_tamper.assignments[0].fold = FoldId(3);
        assert!(
            check_policy_evaluation_certificate(
                &policy_evaluation_certificate(&evaluations[0], &manifest),
                &evaluations[0],
                &assignment_tamper,
            )
            .is_err()
        );

        let (pair_manifest, pair_evaluations) =
            evaluate_bounded_policies(&config, budget(), &sample_policies()[2..]).unwrap();
        let mut term_order_tamper =
            policy_evaluation_certificate(&pair_evaluations[0], &pair_manifest);
        if let DecisionPolicy::Lexicographic2 { primary, secondary } = &mut term_order_tamper.policy
        {
            std::mem::swap(primary, secondary);
        } else {
            panic!("sample pair must remain lexicographic");
        }
        assert!(
            check_policy_evaluation_certificate(
                &term_order_tamper,
                &pair_evaluations[0],
                &pair_manifest,
            )
            .is_err()
        );
    }

    #[test]
    fn pareto_frontier_and_profile_selections_recompute_deterministically() {
        // Full frontier determinism is exercised by the report example. This
        // unit test covers the exact dominance relation on a bounded sample.
        let config = TspCorpusConfig::structural_extremes_v2();
        let (manifest, evaluations) =
            evaluate_bounded_policies(&config, budget(), &sample_policies()).unwrap();
        assert_eq!(manifest.assignments.len(), 200);
        let frontier = pareto_evaluations(&evaluations);
        assert!(!frontier.is_empty());
        assert!(frontier.iter().all(|point| {
            !evaluations.iter().any(|other| {
                other.policy_fingerprint != point.policy_fingerprint
                    && dominates_aggregate(other, point)
            })
        }));
    }

    #[test]
    fn frontier_checker_rejects_tampering() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let (manifest, evaluations) =
            evaluate_bounded_policies(&config, budget(), &sample_policies()).unwrap();
        let exploratory = pareto_evaluations(&evaluations)
            .iter()
            .map(|evaluation| pareto_point(evaluation))
            .collect::<Vec<_>>();
        let baseline = evaluations[0].policy_fingerprint;
        let summaries = evaluations
            .iter()
            .map(|evaluation| PolicyEvaluationSummary {
                policy: evaluation.policy.clone(),
                policy_fingerprint: evaluation.policy_fingerprint,
                folds: evaluation.folds.clone(),
                aggregate: evaluation.aggregate.clone(),
                robustness: CrossFoldRobustness {
                    policy: evaluation.policy_fingerprint,
                    leave_one_fold_out_single_baselines: [baseline; 4],
                    folds_beating_single: 0,
                    folds_losing_to_single: 0,
                    folds_beating_all_tied: 0,
                    folds_losing_to_all_tied: 0,
                },
            })
            .collect::<Vec<_>>();
        let mut report = B3PolicyReport {
            schema_version: 1,
            candidate_count: evaluations.len() as u32,
            fold_manifest: manifest.clone(),
            observed_single_equivalence: Box::new([]),
            evaluations: summaries.into_boxed_slice(),
            frontiers: B3Frontiers {
                exploratory_aggregate: exploratory.into_boxed_slice(),
                frozen_robust: Box::new([]),
            },
            profile_selections: [
                ProfileSelection {
                    profile: PolicySelectionProfile::QualityFirst,
                    policy: None,
                },
                ProfileSelection {
                    profile: PolicySelectionProfile::WorkFirst,
                    policy: None,
                },
                ProfileSelection {
                    profile: PolicySelectionProfile::LowTieReliance,
                    policy: None,
                },
            ],
            advance_candidates: Box::new([]),
            certificates: evaluations
                .iter()
                .map(|evaluation| policy_evaluation_certificate(evaluation, &manifest))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            review_outcome: B3ReviewOutcome::AggregatePairImprovementIsFoldUnstable,
            report_hash: StablePolicyReportHash(semantic_identity("test", "pending")),
        };
        check_b3_frontiers(&report).unwrap();
        report.frontiers.exploratory_aggregate = report
            .frontiers
            .exploratory_aggregate
            .iter()
            .skip(1)
            .cloned()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        assert!(check_b3_frontiers(&report).is_err());
    }
}
