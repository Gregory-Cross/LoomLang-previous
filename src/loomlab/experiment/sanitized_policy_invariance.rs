use crate::loomlab::atomic_metric::{
    AtomicMetricKey, AvailableRepresentationBundle, DecisionContext, DecisionTrace,
    DeterministicSelectedMinimumSpanningTree, ExecutorBudget, ExecutorConfig, ExecutorOutcome,
    MetricAcquisitionEngine, MetricObservationCache, MetricRequest, PartialTourState,
    SanitizedDecisionPolicy, SanitizedPolicyRanker, SearchMode, TspExecutorInstance,
    admissible_actions, apply_transition, execute_single_trajectory,
};
use crate::loomlab::experiment::{
    B3rProgressLog, RepresentationEquivariance, compare_representatives, cycles_equivalent,
    inverse_map_tour, permute_matrix, relabeling_suite, trace_actions_equivariant,
    trace_preorders_equivariant, verify_isomorphism,
};
use crate::loomlab::fingerprint::{
    StablePolicyFingerprint, StablePolicyInvarianceAuditHash, StableProblemHash, semantic_identity,
    writer,
};
use crate::loomlab::tsp::{CorpusPartition, CorpusProfile, TspCorpusConfig, load_for_induction};
use serde::Serialize;
use std::collections::BTreeSet;

const CURRENT_SYMMETRIC_BASIS: [AtomicMetricKey; 4] = [
    AtomicMetricKey::EndpointIncidentRankBest,
    AtomicMetricKey::EndpointIncidentRankWorst,
    AtomicMetricKey::EndpointIncidentExcessBest,
    AtomicMetricKey::EndpointIncidentExcessWorst,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TieResolutionStatus {
    StructurallyResolved,
    CertifiedAutomorphic,
    ObservedOutcomeNeutral,
    OutcomeSensitive,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyValidationStatus {
    StructuralRankingValidated,
    AuditedWidthOneObjectiveStable,
    WidthOneExecutionEquivariant,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TieResolutionCounts {
    pub structurally_resolved: u64,
    pub certified_automorphic: u64,
    pub observed_outcome_neutral: u64,
    pub outcome_sensitive: u64,
    pub unresolved: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FinalPolicyInvarianceAudit {
    pub policy: StablePolicyFingerprint,
    pub instances: u32,
    pub relabelings_per_instance: u16,
    pub semantic_metric_sensitivity: u64,
    pub canonical_tie_break_sensitivity: u64,
    pub exact_cost_invariance: u64,
    pub exact_tour_invariance: u64,
    pub selected_mst_representative_changes: u64,
    pub singleton_decisions: u64,
    pub unresolved_tied_decisions: u64,
    pub current_basis_indistinguishable_decisions: u64,
    pub tie_resolutions: TieResolutionCounts,
    pub validation: Box<[PolicyValidationStatus]>,
    pub audit_hash: StablePolicyInvarianceAuditHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SanitizedInvarianceError {
    #[error("B3r invariance audit may load only structural-v2 discovery data")]
    Corpus,
    #[error("sanitized policy failed during relabeling execution")]
    Execution,
    #[error("relabeling or representation comparison failed")]
    Relabeling,
    #[error("residual ambiguity acquisition failed")]
    Metric,
}

struct AuditedExecution {
    tour: crate::loomlab::atomic_metric::HamiltonianTour,
    trace: DecisionTrace,
}

pub fn audit_sanitized_policy_invariance(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
) -> Result<Box<[FinalPolicyInvarianceAudit]>, SanitizedInvarianceError> {
    audit_sanitized_policy_invariance_with_progress(
        config,
        budget,
        policies,
        B3rProgressLog::silent(),
    )
}

pub fn audit_sanitized_policy_invariance_with_progress(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    policies: &[SanitizedDecisionPolicy],
    progress: B3rProgressLog,
) -> Result<Box<[FinalPolicyInvarianceAudit]>, SanitizedInvarianceError> {
    if config.profile != CorpusProfile::StructuralExtremesV2 {
        return Err(SanitizedInvarianceError::Corpus);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| SanitizedInvarianceError::Corpus)?;
    let mut results = policies
        .iter()
        .map(|policy| {
            Ok((
                policy
                    .fingerprint()
                    .map_err(|_| SanitizedInvarianceError::Execution)?,
                FinalPolicyInvarianceAudit {
                    policy: policy
                        .fingerprint()
                        .map_err(|_| SanitizedInvarianceError::Execution)?,
                    instances: corpus.instances.len() as u32,
                    relabelings_per_instance: 5,
                    semantic_metric_sensitivity: 0,
                    canonical_tie_break_sensitivity: 0,
                    exact_cost_invariance: 0,
                    exact_tour_invariance: 0,
                    selected_mst_representative_changes: 0,
                    singleton_decisions: 0,
                    unresolved_tied_decisions: 0,
                    current_basis_indistinguishable_decisions: 0,
                    tie_resolutions: TieResolutionCounts::default(),
                    validation: Box::new([]),
                    audit_hash: StablePolicyInvarianceAuditHash(semantic_identity(
                        "loom.lab.atomic.b3r-invariance",
                        "pending",
                    )),
                },
            ))
        })
        .collect::<Result<std::collections::BTreeMap<_, _>, SanitizedInvarianceError>>()?;

    progress.emit("invariance.started", 0, corpus.instances.len());
    for (instance_index, corpus_instance) in corpus.instances.iter().enumerate() {
        let original = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| SanitizedInvarianceError::Execution)?;
        let original_mst = DeterministicSelectedMinimumSpanningTree::current_prim(&original)
            .map_err(|_| SanitizedInvarianceError::Execution)?;
        for policy in policies {
            let fingerprint = policy
                .fingerprint()
                .map_err(|_| SanitizedInvarianceError::Execution)?;
            let original_execution =
                run_policy(&original, corpus_instance.problem_hash, policy, budget)?;
            let result = results
                .get_mut(&fingerprint)
                .ok_or(SanitizedInvarianceError::Execution)?;
            audit_residual_ties(&original, &original_execution.trace, result)?;
            for permutation in
                relabeling_suite(corpus_instance.problem_hash, original.matrix.city_count)
            {
                let permuted_matrix = permute_matrix(&original.matrix, &permutation)
                    .map_err(|_| SanitizedInvarianceError::Relabeling)?;
                let permuted = TspExecutorInstance::new(permuted_matrix)
                    .map_err(|_| SanitizedInvarianceError::Relabeling)?;
                verify_isomorphism(&original, &permuted, &permutation)
                    .map_err(|_| SanitizedInvarianceError::Relabeling)?;
                let permuted_mst =
                    DeterministicSelectedMinimumSpanningTree::current_prim(&permuted)
                        .map_err(|_| SanitizedInvarianceError::Relabeling)?;
                let (representation, _) =
                    compare_representatives(&original_mst, &permuted_mst, &permutation);
                result.selected_mst_representative_changes += u64::from(
                    representation
                        == RepresentationEquivariance::EquivalentButDifferentRepresentative,
                );
                let permuted_execution = run_policy(
                    &permuted,
                    StableProblemHash(permuted.stable_fingerprint.0),
                    policy,
                    budget,
                )?;
                let preorder_equivariant = trace_preorders_equivariant(
                    &original_execution.trace,
                    &permuted_execution.trace,
                    &permutation,
                );
                let trace_equivariant = trace_actions_equivariant(
                    &original_execution.trace,
                    &permuted_execution.trace,
                    &permutation,
                );
                let cost_invariant = original_execution.tour.cost == permuted_execution.tour.cost;
                let tour_invariant = cycles_equivalent(
                    &original_execution.tour.ordered_cities,
                    &inverse_map_tour(&permuted_execution.tour.ordered_cities, &permutation),
                );
                result.exact_cost_invariance += u64::from(cost_invariant);
                result.exact_tour_invariance += u64::from(tour_invariant);
                if !preorder_equivariant
                    && representation == RepresentationEquivariance::ExactRepresentativeMatch
                {
                    result.semantic_metric_sensitivity += 1;
                }
                if preorder_equivariant && !trace_equivariant {
                    result.canonical_tie_break_sensitivity += 1;
                }
                if trace_equivariant {
                    // Every compared decision is exact after inverse mapping.
                } else if cost_invariant && tour_invariant {
                    result.tie_resolutions.observed_outcome_neutral += 1;
                } else if !cost_invariant || !tour_invariant {
                    result.tie_resolutions.outcome_sensitive += 1;
                } else {
                    result.tie_resolutions.unresolved += 1;
                }
            }
        }
        progress.emit(
            "invariance.instance_completed",
            instance_index + 1,
            corpus.instances.len(),
        );
    }

    let expected_cases = u64::try_from(corpus.instances.len() * 5)
        .map_err(|_| SanitizedInvarianceError::Execution)?;
    for result in results.values_mut() {
        let mut validation = Vec::new();
        if result.semantic_metric_sensitivity == 0 {
            validation.push(PolicyValidationStatus::StructuralRankingValidated);
        }
        if result.exact_cost_invariance == expected_cases
            && result.exact_tour_invariance == expected_cases
        {
            validation.push(PolicyValidationStatus::AuditedWidthOneObjectiveStable);
        }
        if result.canonical_tie_break_sensitivity == 0
            && result.semantic_metric_sensitivity == 0
            && result.selected_mst_representative_changes == 0
        {
            validation.push(PolicyValidationStatus::WidthOneExecutionEquivariant);
        }
        result.validation = validation.into_boxed_slice();
        result.audit_hash = invariance_hash(result);
    }
    progress.emit(
        "invariance.completed",
        corpus.instances.len(),
        corpus.instances.len(),
    );
    Ok(results.into_values().collect::<Vec<_>>().into_boxed_slice())
}

fn run_policy(
    instance: &TspExecutorInstance,
    problem: StableProblemHash,
    policy: &SanitizedDecisionPolicy,
    budget: ExecutorBudget,
) -> Result<AuditedExecution, SanitizedInvarianceError> {
    let ranker = SanitizedPolicyRanker::new(policy.clone(), problem, 0)
        .map_err(|_| SanitizedInvarianceError::Execution)?;
    match execute_single_trajectory(
        instance,
        &AvailableRepresentationBundle::default(),
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget,
        },
    ) {
        ExecutorOutcome::Completed { tour, trace, .. } => Ok(AuditedExecution { tour, trace }),
        _ => Err(SanitizedInvarianceError::Execution),
    }
}

fn audit_residual_ties(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    result: &mut FinalPolicyInvarianceAudit,
) -> Result<(), SanitizedInvarianceError> {
    let mut state = PartialTourState::initial(instance);
    for entry in trace.entries.iter() {
        let top = entry
            .action_preorder
            .tiers
            .first()
            .ok_or(SanitizedInvarianceError::Execution)?;
        if top.len() == 1 {
            result.singleton_decisions += 1;
            result.tie_resolutions.structurally_resolved += 1;
        } else {
            result.unresolved_tied_decisions += 1;
            let actions = admissible_actions(instance, &state)
                .map_err(|_| SanitizedInvarianceError::Execution)?;
            let representations = AvailableRepresentationBundle::default();
            let context = DecisionContext {
                instance,
                state: &state,
                representations: &representations,
            };
            let request = MetricRequest::new(CURRENT_SYMMETRIC_BASIS.to_vec())
                .map_err(|_| SanitizedInvarianceError::Metric)?;
            let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
            let quote = engine
                .quote(&context, &actions.actions, &request)
                .map_err(|_| SanitizedInvarianceError::Metric)?;
            let transaction = engine
                .begin(&context, &actions.actions, &request, quote)
                .map_err(|_| SanitizedInvarianceError::Metric)?;
            let signatures = top
                .iter()
                .map(|action| {
                    CURRENT_SYMMETRIC_BASIS
                        .iter()
                        .map(|metric| {
                            transaction
                                .bundle()
                                .observation(metric.definition().id, action.edge)
                                .map(|observation| observation.value.clone())
                                .ok_or(SanitizedInvarianceError::Metric)
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<BTreeSet<_>, _>>()?;
            if signatures.len() == 1 {
                result.current_basis_indistinguishable_decisions += 1;
            }
        }
        let actions = admissible_actions(instance, &state)
            .map_err(|_| SanitizedInvarianceError::Execution)?;
        let selected = actions
            .actions
            .iter()
            .find(|action| action.edge == entry.selected_action)
            .copied()
            .ok_or(SanitizedInvarianceError::Execution)?;
        state = apply_transition(instance, state, selected)
            .map_err(|_| SanitizedInvarianceError::Execution)?
            .0;
    }
    Ok(())
}

fn invariance_hash(result: &FinalPolicyInvarianceAudit) -> StablePolicyInvarianceAuditHash {
    let mut hash = writer("loom.lab.atomic.b3r-policy-invariance-v1");
    result.policy.0.write_canonical(&mut hash);
    hash.write_u64(result.semantic_metric_sensitivity);
    hash.write_u64(result.canonical_tie_break_sensitivity);
    hash.write_u64(result.exact_cost_invariance);
    hash.write_u64(result.exact_tour_invariance);
    hash.write_u64(result.selected_mst_representative_changes);
    hash.write_u64(result.singleton_decisions);
    hash.write_u64(result.unresolved_tied_decisions);
    hash.write_u64(result.current_basis_indistinguishable_decisions);
    StablePolicyInvarianceAuditHash(hash.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_claims_are_distinct_and_serializable() {
        assert_ne!(
            serde_json::to_string(&PolicyValidationStatus::StructuralRankingValidated).unwrap(),
            serde_json::to_string(&PolicyValidationStatus::AuditedWidthOneObjectiveStable).unwrap()
        );
        assert_ne!(
            TieResolutionStatus::ObservedOutcomeNeutral,
            TieResolutionStatus::CertifiedAutomorphic
        );
    }
}
