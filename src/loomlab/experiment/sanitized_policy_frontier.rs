use crate::loomlab::atomic_metric::{
    PolicyEvaluationCacheMode, PolicyGrammarManifest, SanitizedDecisionPolicy,
    sanitized_grammar_manifest,
};
use crate::loomlab::experiment::{
    B3rExecutionProvenance, DiscoveryFoldManifest, DynamicExactRegretAggregate, ExactCountRatio,
    FinalPolicyInvarianceAudit, FoldId, SanitizedFoldEvaluation, SanitizedPolicyAggregate,
    SanitizedPolicyEvaluation, SanitizedPolicyEvaluationError, audit_sanitized_policy_invariance,
    compare_exact_regret_aggregates, compare_ratio, evaluate_complete_sanitized_grammar,
    reaggregate_sanitized,
};
use crate::loomlab::fingerprint::{
    StableCorpusHash, StableExecutorSemanticsId, StableFoldManifestHash, StableMetricContractHash,
    StablePolicyFingerprint, StablePolicyGrammarManifestHash, StablePolicySelectionProfileHash,
    StableSanitizedAggregateHash, StableSanitizedEvaluationCertificateHash,
    StableSanitizedFoldHash, StableSanitizedReportHash, StableWorkContractId, semantic_identity,
    writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::TspCorpusConfig;
use serde::Serialize;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyParetoPoint {
    pub policy: StablePolicyFingerprint,
    pub exact_completions: u32,
    pub summed_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub deterministic_work: WorkUnits,
    pub tie_break_reliance: u64,
    pub average_top_tier_size: ExactCountRatio,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyFrontiers {
    pub exploratory: Box<[SanitizedPolicyParetoPoint]>,
    pub robust: Box<[SanitizedPolicyParetoPoint]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TrainingObjectiveVector {
    pub policy: StablePolicyFingerprint,
    pub exact_completions: u32,
    pub summed_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub tie_break_reliance: u64,
    pub average_top_tier_size: ExactCountRatio,
    pub deterministic_work: WorkUnits,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldOutBaselineSelection {
    pub held_out_fold: FoldId,
    pub training_folds: [FoldId; 3],
    pub profile: StablePolicySelectionProfileHash,
    pub eligible_single_count: u32,
    pub selected_single: StablePolicyFingerprint,
    pub training_objective_vector: TrainingObjectiveVector,
    pub candidate_single_vectors: Box<[TrainingObjectiveVector]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyRobustness {
    pub policy: StablePolicyFingerprint,
    pub held_out_baselines: [StablePolicyFingerprint; 4],
    pub dominated_by_all_tied: [bool; 4],
    pub dominated_by_profile_single: [bool; 4],
    pub dominated_by_any_single: [bool; 4],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyEvaluationSummary {
    pub policy: SanitizedDecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub per_fold: [SanitizedFoldEvaluation; 4],
    pub aggregate: SanitizedPolicyAggregate,
    pub robustness: SanitizedPolicyRobustness,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyEvaluationCertificate {
    pub schema_version: u32,
    pub policy: SanitizedDecisionPolicy,
    pub policy_fingerprint: StablePolicyFingerprint,
    pub term_contracts: Box<[StableMetricContractHash]>,
    pub grammar_manifest_hash: StablePolicyGrammarManifestHash,
    pub selection_profile_hash: StablePolicySelectionProfileHash,
    pub discovery_corpus_hash: StableCorpusHash,
    pub fold_manifest_hash: StableFoldManifestHash,
    pub executor_semantics_id: StableExecutorSemanticsId,
    pub work_contract_id: StableWorkContractId,
    pub cache_mode: PolicyEvaluationCacheMode,
    pub fold_result_hashes: [StableSanitizedFoldHash; 4],
    pub aggregate_result_hash: StableSanitizedAggregateHash,
    pub certificate_hash: StableSanitizedEvaluationCertificateHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum B3rReviewOutcome {
    RobustLawfulPair,
    AggregatePairFoldUnstable,
    NoPairImprovesBestSingle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B3rPolicyReport {
    pub schema_version: u32,
    pub grammar: PolicyGrammarManifest,
    pub fold_manifest: DiscoveryFoldManifest,
    pub candidate_count: u32,
    pub held_out_baselines: [HeldOutBaselineSelection; 4],
    pub evaluations: Box<[SanitizedPolicyEvaluationSummary]>,
    pub frontiers: SanitizedPolicyFrontiers,
    pub best_single_policy: StablePolicyFingerprint,
    pub quality_first_policy: Option<StablePolicyFingerprint>,
    pub invariance_audits: Box<[FinalPolicyInvarianceAudit]>,
    pub certificates: Box<[SanitizedPolicyEvaluationCertificate]>,
    pub review_outcome: B3rReviewOutcome,
    pub execution_provenance: B3rExecutionProvenance,
    pub report_hash: StableSanitizedReportHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SanitizedCertificateError {
    #[error("sanitized grammar, policy, or contract identity mismatch")]
    Policy,
    #[error("discovery fold identity mismatch")]
    Fold,
    #[error("result reaggregation mismatch")]
    Result,
    #[error("frontier or robust-admission claim mismatch")]
    Frontier,
    #[error("report hash mismatch")]
    Report,
}

pub fn b3r_executor_semantics_id() -> StableExecutorSemanticsId {
    StableExecutorSemanticsId(semantic_identity(
        "loom.lab.atomic.executor-semantics",
        "single-trajectory-no-pruning-canonical-tiebreak-sanitized-v2",
    ))
}

pub fn b3r_work_contract_id() -> StableWorkContractId {
    StableWorkContractId(semantic_identity(
        "loom.lab.atomic.work-contract",
        "policy-local-cold-cache-staged-representation-aware-v2",
    ))
}

/// Implements `impl:LAB-ATOMIC-B3R-SANITIZED-CERTIFICATE`.
pub fn sanitized_policy_certificate(
    evaluation: &SanitizedPolicyEvaluation,
    grammar: &PolicyGrammarManifest,
    folds: &DiscoveryFoldManifest,
) -> SanitizedPolicyEvaluationCertificate {
    let mut certificate = SanitizedPolicyEvaluationCertificate {
        schema_version: 2,
        policy: evaluation.policy.clone(),
        policy_fingerprint: evaluation.policy_fingerprint,
        term_contracts: policy_contracts(&evaluation.policy),
        grammar_manifest_hash: grammar.manifest_hash,
        selection_profile_hash: grammar.selection_profile.stable_hash,
        discovery_corpus_hash: folds.discovery_corpus_hash,
        fold_manifest_hash: folds.manifest_hash,
        executor_semantics_id: b3r_executor_semantics_id(),
        work_contract_id: b3r_work_contract_id(),
        cache_mode: PolicyEvaluationCacheMode::Cold,
        fold_result_hashes: std::array::from_fn(|index| evaluation.per_fold[index].result_hash),
        aggregate_result_hash: evaluation.aggregate.aggregate_hash,
        certificate_hash: StableSanitizedEvaluationCertificateHash(semantic_identity(
            "loom.lab.atomic.b3r-certificate",
            "pending",
        )),
    };
    certificate.certificate_hash = certificate_hash(&certificate);
    certificate
}

pub fn check_sanitized_policy_certificate(
    certificate: &SanitizedPolicyEvaluationCertificate,
    evaluation: &SanitizedPolicyEvaluation,
    grammar: &PolicyGrammarManifest,
    folds: &DiscoveryFoldManifest,
) -> Result<(), SanitizedCertificateError> {
    let current = sanitized_grammar_manifest();
    evaluation
        .policy
        .validate()
        .map_err(|_| SanitizedCertificateError::Policy)?;
    if grammar != &current
        || certificate.policy != evaluation.policy
        || certificate.policy_fingerprint != evaluation.policy_fingerprint
        || evaluation
            .policy
            .fingerprint()
            .map_err(|_| SanitizedCertificateError::Policy)?
            != evaluation.policy_fingerprint
        || certificate.term_contracts != policy_contracts(&evaluation.policy)
        || certificate.grammar_manifest_hash != grammar.manifest_hash
        || certificate.selection_profile_hash != grammar.selection_profile.stable_hash
        || certificate.executor_semantics_id != b3r_executor_semantics_id()
        || certificate.work_contract_id != b3r_work_contract_id()
        || certificate.cache_mode != PolicyEvaluationCacheMode::Cold
        || certificate.certificate_hash != certificate_hash(certificate)
    {
        return Err(SanitizedCertificateError::Policy);
    }
    if certificate.discovery_corpus_hash != folds.discovery_corpus_hash
        || certificate.fold_manifest_hash != folds.manifest_hash
        || evaluation
            .runs
            .iter()
            .any(|run| folds.fold_for(run.problem) != Some(run.fold))
    {
        return Err(SanitizedCertificateError::Fold);
    }
    let rebuilt =
        reaggregate_sanitized(evaluation).map_err(|_| SanitizedCertificateError::Result)?;
    if rebuilt.per_fold != evaluation.per_fold
        || rebuilt.aggregate != evaluation.aggregate
        || certificate.fold_result_hashes
            != std::array::from_fn(|index| evaluation.per_fold[index].result_hash)
        || certificate.aggregate_result_hash != evaluation.aggregate.aggregate_hash
    {
        return Err(SanitizedCertificateError::Result);
    }
    Ok(())
}

pub fn build_b3r_policy_report(
    config: &TspCorpusConfig,
    budget: crate::loomlab::atomic_metric::ExecutorBudget,
) -> Result<B3rPolicyReport, SanitizedPolicyEvaluationError> {
    let (folds, evaluations, provenance) = evaluate_complete_sanitized_grammar(config, budget)?;
    build_b3r_report_from_evaluations(config, budget, folds, evaluations, provenance)
}

pub fn build_b3r_report_from_evaluations(
    config: &TspCorpusConfig,
    budget: crate::loomlab::atomic_metric::ExecutorBudget,
    folds: DiscoveryFoldManifest,
    evaluations: Box<[SanitizedPolicyEvaluation]>,
    provenance: B3rExecutionProvenance,
) -> Result<B3rPolicyReport, SanitizedPolicyEvaluationError> {
    let grammar = sanitized_grammar_manifest();
    if evaluations.len() != grammar.policy_count as usize {
        return Err(SanitizedPolicyEvaluationError::Policy);
    }
    let all_tied = evaluations
        .iter()
        .find(|evaluation| matches!(evaluation.policy, SanitizedDecisionPolicy::AllTied))
        .ok_or(SanitizedPolicyEvaluationError::Policy)?;
    let singles = evaluations
        .iter()
        .filter(|evaluation| matches!(evaluation.policy, SanitizedDecisionPolicy::Single { .. }))
        .collect::<Vec<_>>();
    let held_out_baselines = std::array::from_fn(|fold| {
        held_out_selection(
            &singles,
            FoldId(fold as u8),
            grammar.selection_profile.stable_hash,
        )
    });
    let baseline_fingerprints =
        std::array::from_fn(|fold| held_out_baselines[fold].selected_single);
    let robustness = evaluations
        .iter()
        .map(|candidate| robustness(candidate, all_tied, &singles, baseline_fingerprints))
        .collect::<std::collections::BTreeMap<_, _>>();
    let exploratory = pareto(&evaluations);
    let robust = exploratory
        .iter()
        .copied()
        .filter(|candidate| {
            let status = &robustness[&candidate.policy_fingerprint];
            !status.dominated_by_all_tied.iter().any(|value| *value)
                && !status
                    .dominated_by_profile_single
                    .iter()
                    .any(|value| *value)
                && policy_contracts(&candidate.policy).iter().all(|contract| {
                    grammar
                        .deployable_terms
                        .iter()
                        .any(|term| term.semantic_contract_hash == *contract)
                })
        })
        .collect::<Vec<_>>();
    let frontiers = SanitizedPolicyFrontiers {
        exploratory: exploratory
            .iter()
            .map(|evaluation| pareto_point(evaluation))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        robust: robust
            .iter()
            .map(|evaluation| pareto_point(evaluation))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    let quality_first_policy = robust
        .iter()
        .copied()
        .min_by(|left, right| {
            quality_cmp(&training_vector(left, None), &training_vector(right, None))
        })
        .map(|evaluation| evaluation.policy_fingerprint);
    let certificates = evaluations
        .iter()
        .map(|evaluation| sanitized_policy_certificate(evaluation, &grammar, &folds))
        .collect::<Vec<_>>();
    for (certificate, evaluation) in certificates.iter().zip(evaluations.iter()) {
        check_sanitized_policy_certificate(certificate, evaluation, &grammar, &folds)
            .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    }
    let best_single = singles
        .iter()
        .copied()
        .min_by(|left, right| {
            quality_cmp(&training_vector(left, None), &training_vector(right, None))
        })
        .ok_or(SanitizedPolicyEvaluationError::Policy)?;
    let mut audited_policies = robust
        .iter()
        .map(|evaluation| evaluation.policy.clone())
        .collect::<Vec<_>>();
    if !audited_policies.contains(&best_single.policy) {
        audited_policies.push(best_single.policy.clone());
    }
    audited_policies.sort_by_key(|policy| policy.fingerprint().expect("validated policy"));
    let invariance_audits = audit_sanitized_policy_invariance(config, budget, &audited_policies)
        .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    let aggregate_better_pair = evaluations.iter().any(|candidate| {
        matches!(
            candidate.policy,
            SanitizedDecisionPolicy::Lexicographic2 { .. }
        ) && quality_cmp(
            &training_vector(candidate, None),
            &training_vector(best_single, None),
        )
        .is_lt()
    });
    let robust_pair = robust.iter().any(|candidate| {
        matches!(
            candidate.policy,
            SanitizedDecisionPolicy::Lexicographic2 { .. }
        ) && quality_cmp(
            &training_vector(candidate, None),
            &training_vector(best_single, None),
        )
        .is_lt()
    });
    let review_outcome = if robust_pair {
        B3rReviewOutcome::RobustLawfulPair
    } else if aggregate_better_pair {
        B3rReviewOutcome::AggregatePairFoldUnstable
    } else {
        B3rReviewOutcome::NoPairImprovesBestSingle
    };
    let summaries = evaluations
        .iter()
        .map(|evaluation| SanitizedPolicyEvaluationSummary {
            policy: evaluation.policy.clone(),
            policy_fingerprint: evaluation.policy_fingerprint,
            per_fold: evaluation.per_fold.clone(),
            aggregate: evaluation.aggregate.clone(),
            robustness: robustness[&evaluation.policy_fingerprint].clone(),
        })
        .collect::<Vec<_>>();
    let mut report = B3rPolicyReport {
        schema_version: 1,
        grammar,
        fold_manifest: folds,
        candidate_count: evaluations.len() as u32,
        held_out_baselines,
        evaluations: summaries.into_boxed_slice(),
        frontiers,
        best_single_policy: best_single.policy_fingerprint,
        quality_first_policy,
        invariance_audits,
        certificates: certificates.into_boxed_slice(),
        review_outcome,
        execution_provenance: provenance,
        report_hash: StableSanitizedReportHash(semantic_identity(
            "loom.lab.atomic.b3r-report",
            "pending",
        )),
    };
    report.report_hash =
        report_hash(&report).map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    verify_b3r_report(&report, &evaluations)
        .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
    Ok(report)
}

pub fn verify_b3r_report(
    report: &B3rPolicyReport,
    evaluations: &[SanitizedPolicyEvaluation],
) -> Result<(), SanitizedCertificateError> {
    if report.grammar != sanitized_grammar_manifest()
        || report.candidate_count as usize != evaluations.len()
        || report.evaluations.len() != evaluations.len()
        || report.certificates.len() != evaluations.len()
        || report.invariance_audits.len()
            != report
                .frontiers
                .robust
                .iter()
                .map(|point| point.policy)
                .chain(std::iter::once(report.best_single_policy))
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        || report.report_hash
            != report_hash(report).map_err(|_| SanitizedCertificateError::Report)?
    {
        return Err(SanitizedCertificateError::Report);
    }
    for ((summary, certificate), evaluation) in report
        .evaluations
        .iter()
        .zip(report.certificates.iter())
        .zip(evaluations.iter())
    {
        if summary.policy != evaluation.policy
            || summary.policy_fingerprint != evaluation.policy_fingerprint
            || summary.per_fold != evaluation.per_fold
            || summary.aggregate != evaluation.aggregate
        {
            return Err(SanitizedCertificateError::Result);
        }
        check_sanitized_policy_certificate(
            certificate,
            evaluation,
            &report.grammar,
            &report.fold_manifest,
        )?;
    }
    let exploratory = pareto(evaluations)
        .iter()
        .map(|evaluation| pareto_point(evaluation))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    if exploratory != report.frontiers.exploratory {
        return Err(SanitizedCertificateError::Frontier);
    }
    Ok(())
}

fn held_out_selection(
    singles: &[&SanitizedPolicyEvaluation],
    held_out: FoldId,
    profile: StablePolicySelectionProfileHash,
) -> HeldOutBaselineSelection {
    let mut candidates = singles
        .iter()
        .map(|evaluation| training_vector(evaluation, Some(held_out)))
        .collect::<Vec<_>>();
    candidates.sort_by(quality_cmp);
    HeldOutBaselineSelection {
        held_out_fold: held_out,
        training_folds: std::array::from_fn(|index| {
            FoldId(
                (0_u8..4)
                    .filter(|fold| *fold != held_out.0)
                    .nth(index)
                    .unwrap(),
            )
        }),
        profile,
        eligible_single_count: candidates.len() as u32,
        selected_single: candidates[0].policy,
        training_objective_vector: candidates[0].clone(),
        candidate_single_vectors: candidates.into_boxed_slice(),
    }
}

fn training_vector(
    evaluation: &SanitizedPolicyEvaluation,
    held_out: Option<FoldId>,
) -> TrainingObjectiveVector {
    let runs = evaluation
        .runs
        .iter()
        .filter(|run| Some(run.fold) != held_out)
        .collect::<Vec<_>>();
    TrainingObjectiveVector {
        policy: evaluation.policy_fingerprint,
        exact_completions: runs
            .iter()
            .try_fold(0_u32, |sum, run| sum.checked_add(u32::from(run.optimal)))
            .expect("corpus manifest bounds completion count"),
        summed_regret: crate::loomlab::experiment::aggregate_exact_regrets_canonical(
            runs.iter().filter_map(|run| run.regret),
        ),
        maximum_regret: runs
            .iter()
            .filter_map(|run| run.regret)
            .max_by(|left, right| left.cmp_value(*right)),
        tie_break_reliance: runs
            .iter()
            .try_fold(0_u64, |sum, run| sum.checked_add(run.tie_break_reliance))
            .expect("corpus manifest bounds tie count"),
        average_top_tier_size: ExactCountRatio::new(
            runs.iter()
                .try_fold(0_u64, |sum, run| {
                    sum.checked_add(run.total_top_tier_members)
                })
                .expect("manifest-bounded top-tier total"),
            runs.iter()
                .try_fold(0_u64, |sum, run| sum.checked_add(run.decision_count))
                .expect("manifest-bounded decision total"),
        )
        .expect("nonzero decisions or canonical no-observations"),
        deterministic_work: WorkUnits(
            runs.iter()
                .try_fold(0_u64, |sum, run| {
                    sum.checked_add(run.work.deterministic_total().0)
                })
                .expect("corpus and work manifests bound deterministic work"),
        ),
    }
}

fn quality_cmp(left: &TrainingObjectiveVector, right: &TrainingObjectiveVector) -> Ordering {
    right
        .exact_completions
        .cmp(&left.exact_completions)
        .then_with(|| compare_exact_regret_aggregates(&left.summed_regret, &right.summed_regret))
        .then_with(|| compare_optional_regret(left.maximum_regret, right.maximum_regret))
        .then_with(|| left.tie_break_reliance.cmp(&right.tie_break_reliance))
        .then_with(|| compare_ratio(left.average_top_tier_size, right.average_top_tier_size))
        .then_with(|| left.deterministic_work.0.cmp(&right.deterministic_work.0))
        .then_with(|| left.policy.cmp(&right.policy))
}

fn robustness(
    candidate: &SanitizedPolicyEvaluation,
    all_tied: &SanitizedPolicyEvaluation,
    singles: &[&SanitizedPolicyEvaluation],
    baselines: [StablePolicyFingerprint; 4],
) -> (StablePolicyFingerprint, SanitizedPolicyRobustness) {
    let mut result = SanitizedPolicyRobustness {
        policy: candidate.policy_fingerprint,
        held_out_baselines: baselines,
        dominated_by_all_tied: [false; 4],
        dominated_by_profile_single: [false; 4],
        dominated_by_any_single: [false; 4],
    };
    for fold in 0..4 {
        let baseline = singles
            .iter()
            .find(|single| single.policy_fingerprint == baselines[fold])
            .unwrap();
        result.dominated_by_all_tied[fold] =
            dominates_fold(&all_tied.per_fold[fold], &candidate.per_fold[fold]);
        result.dominated_by_profile_single[fold] =
            dominates_fold(&baseline.per_fold[fold], &candidate.per_fold[fold]);
        result.dominated_by_any_single[fold] = singles
            .iter()
            .any(|single| dominates_fold(&single.per_fold[fold], &candidate.per_fold[fold]));
    }
    (candidate.policy_fingerprint, result)
}

fn pareto(evaluations: &[SanitizedPolicyEvaluation]) -> Vec<&SanitizedPolicyEvaluation> {
    evaluations
        .iter()
        .filter(|candidate| {
            !evaluations.iter().any(|other| {
                other.policy_fingerprint != candidate.policy_fingerprint
                    && dominates_aggregate(&other.aggregate, &candidate.aggregate)
            })
        })
        .collect()
}

fn dominates_aggregate(left: &SanitizedPolicyAggregate, right: &SanitizedPolicyAggregate) -> bool {
    let regret = compare_exact_regret_aggregates(
        &left.summed_normalized_regret,
        &right.summed_normalized_regret,
    );
    let maximum = compare_optional_regret(left.maximum_regret, right.maximum_regret);
    let tier = compare_ratio(left.average_top_tier_size, right.average_top_tier_size);
    let no_worse = left.exact_completions >= right.exact_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.deterministic_work.0 <= right.deterministic_work.0
        && left.tie_break_reliance <= right.tie_break_reliance
        && tier != Ordering::Greater;
    let strict = left.exact_completions > right.exact_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.deterministic_work.0 < right.deterministic_work.0
        || left.tie_break_reliance < right.tie_break_reliance
        || tier == Ordering::Less;
    no_worse && strict
}

fn dominates_fold(left: &SanitizedFoldEvaluation, right: &SanitizedFoldEvaluation) -> bool {
    let regret = compare_exact_regret_aggregates(
        &left.summed_normalized_regret,
        &right.summed_normalized_regret,
    );
    let maximum = compare_optional_regret(left.maximum_regret, right.maximum_regret);
    let tier = compare_ratio(left.average_top_tier_size, right.average_top_tier_size);
    let no_worse = left.exact_completions >= right.exact_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.deterministic_work.0 <= right.deterministic_work.0
        && left.tie_break_reliance <= right.tie_break_reliance
        && tier != Ordering::Greater;
    let strict = left.exact_completions > right.exact_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.deterministic_work.0 < right.deterministic_work.0
        || left.tie_break_reliance < right.tie_break_reliance
        || tier == Ordering::Less;
    no_worse && strict
}

fn pareto_point(evaluation: &SanitizedPolicyEvaluation) -> SanitizedPolicyParetoPoint {
    SanitizedPolicyParetoPoint {
        policy: evaluation.policy_fingerprint,
        exact_completions: evaluation.aggregate.exact_completions,
        summed_regret: evaluation.aggregate.summed_normalized_regret.clone(),
        maximum_regret: evaluation.aggregate.maximum_regret,
        deterministic_work: evaluation.aggregate.deterministic_work,
        tie_break_reliance: evaluation.aggregate.tie_break_reliance,
        average_top_tier_size: evaluation.aggregate.average_top_tier_size,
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

fn policy_contracts(policy: &SanitizedDecisionPolicy) -> Box<[StableMetricContractHash]> {
    match policy {
        SanitizedDecisionPolicy::AllTied => Vec::new().into_boxed_slice(),
        SanitizedDecisionPolicy::Single { term } => {
            vec![term.semantic_contract_hash].into_boxed_slice()
        }
        SanitizedDecisionPolicy::Lexicographic2 { primary, secondary } => vec![
            primary.semantic_contract_hash,
            secondary.semantic_contract_hash,
        ]
        .into_boxed_slice(),
    }
}

fn certificate_hash(
    certificate: &SanitizedPolicyEvaluationCertificate,
) -> StableSanitizedEvaluationCertificateHash {
    let mut hash = writer("loom.lab.atomic.b3r-policy-certificate-v2");
    hash.write_u32(certificate.schema_version);
    certificate.policy_fingerprint.0.write_canonical(&mut hash);
    hash.write_u64(certificate.term_contracts.len() as u64);
    for contract in certificate.term_contracts.iter() {
        contract.0.write_canonical(&mut hash);
    }
    certificate
        .grammar_manifest_hash
        .0
        .write_canonical(&mut hash);
    certificate
        .selection_profile_hash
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
    hash.write_u8(match certificate.cache_mode {
        PolicyEvaluationCacheMode::Cold => 0,
    });
    hash.write_u64(certificate.fold_result_hashes.len() as u64);
    for fold in certificate.fold_result_hashes {
        fold.0.write_canonical(&mut hash);
    }
    certificate
        .aggregate_result_hash
        .0
        .write_canonical(&mut hash);
    StableSanitizedEvaluationCertificateHash(hash.finish())
}

fn report_hash(
    report: &B3rPolicyReport,
) -> Result<StableSanitizedReportHash, SanitizedCertificateError> {
    let mut canonical = report.clone();
    canonical.report_hash = StableSanitizedReportHash(semantic_identity(
        "loom.lab.atomic.b3r-report-v2",
        "pending",
    ));
    // Execution provenance is intentionally outside the scientific payload.
    canonical.execution_provenance = B3rExecutionProvenance {
        schedule_version: 0,
        requested_workers: 0,
        effective_workers: 0,
    };
    let bytes = serde_json::to_vec(&canonical).map_err(|_| SanitizedCertificateError::Report)?;
    let mut hash = writer("loom.lab.atomic.b3r-policy-report-v2");
    hash.write_u64(bytes.len() as u64);
    hash.write_str(std::str::from_utf8(&bytes).map_err(|_| SanitizedCertificateError::Report)?);
    Ok(StableSanitizedReportHash(hash.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        AtomicMetricKey, MetricDirection, MetricTerm, SanitizedMetricTerm,
    };

    #[test]
    fn profile_is_frozen_inside_the_grammar_manifest() {
        let grammar = sanitized_grammar_manifest();
        assert_eq!(
            grammar.selection_profile.objective_order[0],
            "exact_completions_descending"
        );
        assert_eq!(
            grammar.policy_count as usize,
            1 + grammar.deployable_terms.len().pow(2)
        );
    }

    #[test]
    fn research_only_term_cannot_be_injected_into_a_sanitized_certificate() {
        let raw = MetricTerm::new(
            AtomicMetricKey::EndpointVIncidentWeightRank,
            MetricDirection::Minimize,
        );
        assert!(SanitizedMetricTerm::from_term(raw).is_err());
    }
}
