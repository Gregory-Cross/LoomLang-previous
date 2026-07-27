use super::symmetry_audit::{map_edge, permute_matrix, relabeling_suite, verify_isomorphism};
use crate::loomlab::atomic_metric::{
    AdmissibleEdge, AtomicMetricKey, AvailableRepresentationBundle, CanonicalEdgeId,
    DecisionContext, DecisionPolicy, DecisionTrace, DeterministicSelectedMinimumSpanningTree,
    EndpointIncidentSummary, ExactMetricValue, ExactPolicyRanker, ExecutorBudget, ExecutorConfig,
    ExecutorOutcome, MetricAcquisitionEngine, MetricDirection, MetricObservationBundle,
    MetricObservationCache, MetricRequest, MetricTerm, PartialTourState, SearchMode,
    TspExecutorInstance, admissible_actions, apply_transition, execute_single_trajectory,
    symmetric_endpoint_value_from_roles,
};
use crate::loomlab::experiment::{
    DynamicExactRegretAggregate, EnumeratedOptimalCompletionEvaluator, EvaluatedMetricTrajectory,
    FoldId, MetricIntervention, MetricInterventionDirection, MetricTrajectoryError,
    OptimalCompletionEvaluator, SingleMetricIntervention, TrajectoryTermination,
    aggregate_exact_regrets, audit_metric_trajectory, build_discovery_fold_manifest,
    run_metric_intervention,
};
use crate::loomlab::fingerprint::{
    StableB2dReportHash, StableCorpusHash, StableFingerprint, StableProblemHash, semantic_identity,
    writer,
};
use crate::loomlab::metrics::{ExactRegret, WorkUnits};
use crate::loomlab::tsp::{CorpusPartition, TspCorpusConfig, load_for_induction};
use serde::Serialize;
use std::collections::BTreeMap;

const SYMMETRIC_METRICS: [AtomicMetricKey; 4] = [
    AtomicMetricKey::EndpointIncidentRankBest,
    AtomicMetricKey::EndpointIncidentRankWorst,
    AtomicMetricKey::EndpointIncidentExcessBest,
    AtomicMetricKey::EndpointIncidentExcessWorst,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ExactRatio {
    pub numerator: u64,
    pub denominator: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FoldBitSet(pub u8);

impl FoldBitSet {
    fn insert(&mut self, fold: FoldId) {
        self.0 |= 1 << fold.0;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MetricSymmetryAuditManifest {
    pub schema_version: u32,
    pub discovery_corpus_hash: StableCorpusHash,
    pub state_count: u32,
    pub edge_observation_count: u64,
    pub relabelings_per_instance: u16,
    pub state_corpus_hash: StableFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SymmetryMetricAudit {
    pub metric: crate::loomlab::atomic_metric::MetricDefinitionId,
    pub metric_name: &'static str,
    pub endpoint_swap_failures: u64,
    pub exact_value_relabeling_failures: u64,
    pub action_preorder_relabeling_failures: u64,
    pub cache_equivalence_failures: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NegativeControlAudit {
    pub metric: Option<crate::loomlab::atomic_metric::MetricDefinitionId>,
    pub exact_value_relabeling_failures: u64,
    pub action_preorder_relabeling_failures: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SymmetricMetricTrajectoryAudit {
    pub metric: crate::loomlab::atomic_metric::MetricDefinitionId,
    pub exact_completions: u32,
    pub summed_normalized_regret: DynamicExactRegretAggregate,
    pub maximum_regret: Option<ExactRegret>,
    pub counterfactual_rescues_over_null: u64,
    pub counterfactual_harms_against_null: u64,
    pub average_top_tier_size: ExactRatio,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub deterministic_work: WorkUnits,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub budget_exhaustions: u32,
    pub invariant_failures: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TieRefinementAudit {
    pub secondary_metric: crate::loomlab::atomic_metric::MetricDefinitionId,
    pub primary_decisions: u64,
    pub ambiguous_primary_decisions: u64,
    pub top_tier_actions_before: u64,
    pub top_tier_actions_after: u64,
    pub selected_action_changed: u64,
    pub refinement_rescues: u64,
    pub refinement_harms: u64,
    pub both_preserve: u64,
    pub neither_preserves: u64,
    pub folds_with_positive_net_rescue: FoldBitSet,
    pub folds_with_negative_net_rescue: FoldBitSet,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TieCeilingAudit {
    pub primary_tied_action_sets: u64,
    pub current_basis_indistinguishable_sets: u64,
    pub certified_automorphic_sets: u64,
    pub unresolved_invariant_ties: u64,
    pub partially_refined_sets: u64,
    pub singleton_refinements: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum B2dReviewDisposition {
    SymmetricMetricUsefulAndStable,
    SymmetricMetricsFoldUnstable,
    SymmetricMetricsDoNotResolveTies,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B2dSymmetricMetricAuditReport {
    pub schema_version: u32,
    pub manifest: MetricSymmetryAuditManifest,
    pub fold_manifest_hash: crate::loomlab::fingerprint::StableFoldManifestHash,
    pub symmetry: Box<[SymmetryMetricAudit]>,
    pub negative_control: NegativeControlAudit,
    pub trajectories: Box<[SymmetricMetricTrajectoryAudit]>,
    pub tie_refinement: Box<[TieRefinementAudit]>,
    pub tie_ceiling: TieCeilingAudit,
    pub review_disposition: B2dReviewDisposition,
    pub adversarial_instances_read: u32,
    pub sealed_instances_read: u32,
    pub policy_promoted: bool,
    pub report_hash: StableB2dReportHash,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum B2dAuditError {
    #[error("B2d may read only the structural-v2 discovery corpus")]
    Corpus,
    #[error("B2d executor or trace replay failed")]
    Execution,
    #[error("B2d exact metric acquisition failed")]
    Metric,
    #[error("B2d relabeling was not an exact isomorphism")]
    Relabeling,
    #[error("B2d offline optimal-support evaluation failed")]
    Oracle,
    #[error("B2d report arithmetic overflowed")]
    Overflow,
    #[error("B2d report validation failed")]
    Validation,
    #[error("B2d report serialization failed")]
    Serialization,
}

#[derive(Default)]
struct TrajectoryAccumulator {
    exact_completions: u32,
    regrets: Vec<ExactRegret>,
    maximum_regret: Option<ExactRegret>,
    rescues: u64,
    harms: u64,
    top_members: u64,
    decisions: u64,
    maximum_top: u16,
    tie_reliance: u64,
    work: u64,
    cache_hits: u64,
    cache_misses: u64,
    budget_exhaustions: u32,
    invariant_failures: u32,
}

impl TrajectoryAccumulator {
    fn observe(&mut self, evaluated: &EvaluatedMetricTrajectory) -> Result<(), B2dAuditError> {
        let trajectory = &evaluated.trajectory;
        self.exact_completions = self
            .exact_completions
            .checked_add(u32::from(
                trajectory.final_tour_cost == Some(evaluated.survival.optimal_tour_cost),
            ))
            .ok_or(B2dAuditError::Overflow)?;
        if let Some(regret) = evaluated.survival.final_regret {
            self.regrets.push(regret);
            if self
                .maximum_regret
                .is_none_or(|current| current.cmp_value(regret).is_lt())
            {
                self.maximum_regret = Some(regret);
            }
        }
        self.rescues = checked_add(
            self.rescues,
            evaluated.survival.null_differential.metric_only_preserves,
        )?;
        self.harms = checked_add(
            self.harms,
            evaluated.survival.null_differential.null_only_preserves,
        )?;
        for entry in trajectory.trace.entries.iter() {
            self.decisions = checked_add(self.decisions, 1)?;
            self.top_members = checked_add(self.top_members, u64::from(entry.top_tier_size))?;
            self.maximum_top = self.maximum_top.max(entry.top_tier_size);
            self.cache_hits = checked_add(self.cache_hits, u64::from(entry.cache_hits))?;
            self.cache_misses = checked_add(self.cache_misses, u64::from(entry.cache_misses))?;
        }
        self.tie_reliance = checked_add(
            self.tie_reliance,
            trajectory
                .trace
                .entries
                .iter()
                .filter(|entry| entry.canonical_tiebreak_used)
                .count() as u64,
        )?;
        self.work = checked_add(
            self.work,
            trajectory
                .work
                .deterministic_total()
                .0
                .checked_add(trajectory.representation_work.0)
                .ok_or(B2dAuditError::Overflow)?,
        )?;
        match trajectory.termination {
            TrajectoryTermination::BudgetExhausted { .. } => self.budget_exhaustions += 1,
            TrajectoryTermination::InvariantViolation { .. }
            | TrajectoryTermination::EmergencyTimeout { .. } => self.invariant_failures += 1,
            _ => {}
        }
        Ok(())
    }

    fn finish(self, metric: AtomicMetricKey) -> SymmetricMetricTrajectoryAudit {
        SymmetricMetricTrajectoryAudit {
            metric: metric.definition().id,
            exact_completions: self.exact_completions,
            summed_normalized_regret: aggregate_exact_regrets(self.regrets.iter().copied()),
            maximum_regret: self.maximum_regret,
            counterfactual_rescues_over_null: self.rescues,
            counterfactual_harms_against_null: self.harms,
            average_top_tier_size: ExactRatio {
                numerator: self.top_members,
                denominator: self.decisions,
            },
            maximum_top_tier_size: self.maximum_top,
            tie_break_reliance: self.tie_reliance,
            deterministic_work: WorkUnits(self.work),
            cache_hits: self.cache_hits,
            cache_misses: self.cache_misses,
            budget_exhaustions: self.budget_exhaustions,
            invariant_failures: self.invariant_failures,
        }
    }
}

struct RelabeledState {
    permutation: super::symmetry_audit::CityPermutation,
    instance: TspExecutorInstance,
    state: PartialTourState,
}

/// Discovery-only B2d audit. Metric execution never receives oracle state.
/// Implements `impl:LAB-ATOMIC-SYMMETRIC-METRIC-AUDIT` and
/// `impl:LAB-ATOMIC-SYMMETRIC-TIE-REFINEMENT`.
pub fn build_b2d_symmetric_metric_audit(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<B2dSymmetricMetricAuditReport, B2dAuditError> {
    if config.profile != crate::loomlab::tsp::CorpusProfile::StructuralExtremesV2 {
        return Err(B2dAuditError::Corpus);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| B2dAuditError::Corpus)?;
    if corpus.instances.len() != 200 {
        return Err(B2dAuditError::Corpus);
    }
    let folds = build_discovery_fold_manifest(config).map_err(|_| B2dAuditError::Corpus)?;
    let mut symmetry = SYMMETRIC_METRICS
        .into_iter()
        .map(|metric| {
            (
                metric,
                SymmetryMetricAudit {
                    metric: metric.definition().id,
                    metric_name: metric.name(),
                    endpoint_swap_failures: 0,
                    exact_value_relabeling_failures: 0,
                    action_preorder_relabeling_failures: 0,
                    cache_equivalence_failures: 0,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut negative = NegativeControlAudit {
        metric: Some(AtomicMetricKey::EndpointVIncidentWeightRank.definition().id),
        ..NegativeControlAudit::default()
    };
    let mut trajectory = SYMMETRIC_METRICS
        .into_iter()
        .map(|metric| (metric, TrajectoryAccumulator::default()))
        .collect::<BTreeMap<_, _>>();
    let mut refinement = SYMMETRIC_METRICS
        .into_iter()
        .map(|metric| {
            (
                metric,
                TieRefinementAudit {
                    secondary_metric: metric.definition().id,
                    primary_decisions: 0,
                    ambiguous_primary_decisions: 0,
                    top_tier_actions_before: 0,
                    top_tier_actions_after: 0,
                    selected_action_changed: 0,
                    refinement_rescues: 0,
                    refinement_harms: 0,
                    both_preserve: 0,
                    neither_preserves: 0,
                    folds_with_positive_net_rescue: FoldBitSet::default(),
                    folds_with_negative_net_rescue: FoldBitSet::default(),
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut fold_net = SYMMETRIC_METRICS
        .into_iter()
        .map(|metric| (metric, [0_i64; 4]))
        .collect::<BTreeMap<_, _>>();
    let mut tie_ceiling = TieCeilingAudit::default();
    let mut state_count = 0_u32;
    let mut edge_count = 0_u64;
    let mut state_hash = writer("loom.lab.atomic.b2d-state-corpus-v1");

    for corpus_instance in corpus.instances.iter() {
        let instance = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| B2dAuditError::Execution)?;
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(&instance)
            .map_err(|_| B2dAuditError::Execution)?;
        let representations = AvailableRepresentationBundle::default().with_selected_mst(selected);
        let evaluator = EnumeratedOptimalCompletionEvaluator::build(&instance)
            .map_err(|_| B2dAuditError::Oracle)?;
        let fold = folds
            .fold_for(corpus_instance.problem_hash)
            .ok_or(B2dAuditError::Corpus)?;

        for metric in SYMMETRIC_METRICS {
            let intervention = MetricIntervention::Single(
                SingleMetricIntervention::new(metric, MetricInterventionDirection::Minimize)
                    .map_err(|_| B2dAuditError::Execution)?,
            );
            let live = run_metric_intervention(
                corpus_instance.problem_hash,
                corpus_instance.family,
                u32::try_from(corpus_instance.ordinal).map_err(|_| B2dAuditError::Overflow)?,
                &instance,
                intervention,
                true,
                budget,
            )
            .map_err(map_trajectory_error)?;
            let evaluated = audit_metric_trajectory(&instance, live, &evaluator)
                .map_err(|_| B2dAuditError::Oracle)?;
            trajectory.get_mut(&metric).unwrap().observe(&evaluated)?;
        }

        let pair_trace = run_trace(
            &instance,
            &representations,
            DecisionPolicy::Lexicographic2 {
                primary: MetricTerm::new(
                    AtomicMetricKey::SelectedMstReplacementSlack,
                    MetricDirection::Minimize,
                ),
                secondary: MetricTerm::new(
                    AtomicMetricKey::EndpointVIncidentWeightRank,
                    MetricDirection::Minimize,
                ),
            },
            budget,
        )?;
        audit_state_corpus(
            corpus_instance.problem_hash,
            &instance,
            &pair_trace,
            &mut symmetry,
            &mut negative,
            &mut state_count,
            &mut edge_count,
            &mut state_hash,
        )?;

        let primary = run_metric_intervention(
            corpus_instance.problem_hash,
            corpus_instance.family,
            u32::try_from(corpus_instance.ordinal).map_err(|_| B2dAuditError::Overflow)?,
            &instance,
            MetricIntervention::Single(
                SingleMetricIntervention::new(
                    AtomicMetricKey::SelectedMstReplacementSlack,
                    MetricInterventionDirection::Minimize,
                )
                .map_err(|_| B2dAuditError::Execution)?,
            ),
            false,
            budget,
        )
        .map_err(map_trajectory_error)?;
        audit_tie_refinement(
            &instance,
            &representations,
            &primary.trace.entries,
            &evaluator,
            fold,
            &mut refinement,
            &mut fold_net,
            &mut tie_ceiling,
        )?;
    }

    if state_count != 1_600 || edge_count != 26_161 {
        return Err(B2dAuditError::Validation);
    }
    for metric in SYMMETRIC_METRICS {
        for fold in 0..4 {
            let net = fold_net[&metric][fold];
            if net > 0 {
                refinement
                    .get_mut(&metric)
                    .unwrap()
                    .folds_with_positive_net_rescue
                    .insert(FoldId(fold as u8));
            } else if net < 0 {
                refinement
                    .get_mut(&metric)
                    .unwrap()
                    .folds_with_negative_net_rescue
                    .insert(FoldId(fold as u8));
            }
        }
    }
    tie_ceiling.unresolved_invariant_ties = tie_ceiling.current_basis_indistinguishable_sets;
    let tie_refinement = SYMMETRIC_METRICS
        .into_iter()
        .map(|metric| refinement.remove(&metric).unwrap())
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let review_disposition = review_disposition(&tie_refinement);
    let mut report = B2dSymmetricMetricAuditReport {
        schema_version: 1,
        manifest: MetricSymmetryAuditManifest {
            schema_version: 1,
            discovery_corpus_hash: corpus.identity.corpus_hash,
            state_count,
            edge_observation_count: edge_count,
            relabelings_per_instance: 5,
            state_corpus_hash: state_hash.finish(),
        },
        fold_manifest_hash: folds.manifest_hash,
        symmetry: SYMMETRIC_METRICS
            .into_iter()
            .map(|metric| symmetry.remove(&metric).unwrap())
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        negative_control: negative,
        trajectories: SYMMETRIC_METRICS
            .into_iter()
            .map(|metric| trajectory.remove(&metric).unwrap().finish(metric))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        tie_refinement,
        tie_ceiling,
        review_disposition,
        adversarial_instances_read: 0,
        sealed_instances_read: 0,
        policy_promoted: false,
        report_hash: pending_report_hash(),
    };
    report.report_hash = report_hash(&report)?;
    verify_b2d_symmetric_metric_audit(&report)?;
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn audit_state_corpus(
    problem: StableProblemHash,
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
    symmetry: &mut BTreeMap<AtomicMetricKey, SymmetryMetricAudit>,
    negative: &mut NegativeControlAudit,
    state_count: &mut u32,
    edge_count: &mut u64,
    state_hash: &mut crate::loomlab::fingerprint::StableHashWriter,
) -> Result<(), B2dAuditError> {
    let permutations = relabeling_suite(problem, instance.matrix.city_count);
    let mut relabeled = permutations
        .into_iter()
        .map(|permutation| {
            let matrix = permute_matrix(&instance.matrix, &permutation)
                .map_err(|_| B2dAuditError::Relabeling)?;
            let permuted =
                TspExecutorInstance::new(matrix).map_err(|_| B2dAuditError::Relabeling)?;
            verify_isomorphism(instance, &permuted, &permutation)
                .map_err(|_| B2dAuditError::Relabeling)?;
            let state = PartialTourState::initial(&permuted);
            Ok(RelabeledState {
                permutation,
                instance: permuted,
                state,
            })
        })
        .collect::<Result<Vec<_>, B2dAuditError>>()?;
    let mut state = PartialTourState::initial(instance);
    let request =
        MetricRequest::new(SYMMETRIC_METRICS.to_vec()).map_err(|_| B2dAuditError::Metric)?;
    for entry in trace.entries.iter() {
        let actions = admissible_actions(instance, &state).map_err(|_| B2dAuditError::Execution)?;
        *state_count = state_count.checked_add(1).ok_or(B2dAuditError::Overflow)?;
        *edge_count = edge_count
            .checked_add(actions.actions.len() as u64)
            .ok_or(B2dAuditError::Overflow)?;
        problem.0.write_canonical(state_hash);
        state.semantic_fingerprint.0.write_canonical(state_hash);
        state_hash.write_len(actions.actions.len());
        for action in actions.actions.iter() {
            state_hash.write_u32(u32::from(action.edge.left));
            state_hash.write_u32(u32::from(action.edge.right));
        }
        let context = DecisionContext {
            instance,
            state: &state,
            representations: &AvailableRepresentationBundle::default(),
        };
        let original = acquire(&context, &actions.actions, &request, false)?;
        let (cold, warm) = acquire_cold_and_warm(&context, &actions.actions, &request)?;
        let cache_equal = original.semantic_values() == cold.semantic_values()
            && original.semantic_values() == warm.semantic_values();
        if !cache_equal {
            for audit in symmetry.values_mut() {
                audit.cache_equivalence_failures += 1;
            }
        }
        let incident = EndpointIncidentSummary::build(&context, &actions.actions)
            .map_err(|_| B2dAuditError::Metric)?;
        for action in actions.actions.iter() {
            let weight = instance
                .edge_cost(action.edge)
                .ok_or(B2dAuditError::Metric)?;
            for metric in SYMMETRIC_METRICS {
                let forward = symmetric_endpoint_value_from_roles(
                    &context,
                    &actions.actions,
                    &incident,
                    metric,
                    action.edge.left,
                    action.edge.right,
                    weight,
                )
                .map_err(|_| B2dAuditError::Metric)?;
                let reversed = symmetric_endpoint_value_from_roles(
                    &context,
                    &actions.actions,
                    &incident,
                    metric,
                    action.edge.right,
                    action.edge.left,
                    weight,
                )
                .map_err(|_| B2dAuditError::Metric)?;
                symmetry.get_mut(&metric).unwrap().endpoint_swap_failures +=
                    u64::from(forward != reversed);
            }
        }
        let original_v = acquire(
            &context,
            &actions.actions,
            &MetricRequest::single(AtomicMetricKey::EndpointVIncidentWeightRank),
            false,
        )?;
        for relabeled_state in &relabeled {
            let permuted_actions =
                admissible_actions(&relabeled_state.instance, &relabeled_state.state)
                    .map_err(|_| B2dAuditError::Execution)?;
            let permuted_context = DecisionContext {
                instance: &relabeled_state.instance,
                state: &relabeled_state.state,
                representations: &AvailableRepresentationBundle::default(),
            };
            let permuted = acquire(
                &permuted_context,
                &permuted_actions.actions,
                &request,
                false,
            )?;
            for metric in SYMMETRIC_METRICS {
                let id = metric.definition().id;
                for action in actions.actions.iter() {
                    let mapped = map_edge(action.edge, &relabeled_state.permutation.forward);
                    let left = original
                        .observation(id, action.edge)
                        .ok_or(B2dAuditError::Metric)?;
                    let right = permuted
                        .observation(id, mapped)
                        .ok_or(B2dAuditError::Metric)?;
                    symmetry
                        .get_mut(&metric)
                        .unwrap()
                        .exact_value_relabeling_failures += u64::from(left.value != right.value);
                }
                let original_tiers = metric_tiers(
                    &actions.actions,
                    &original,
                    metric,
                    Some(&relabeled_state.permutation.forward),
                )?;
                let permuted_tiers =
                    metric_tiers(&permuted_actions.actions, &permuted, metric, None)?;
                symmetry
                    .get_mut(&metric)
                    .unwrap()
                    .action_preorder_relabeling_failures +=
                    u64::from(original_tiers != permuted_tiers);
            }
            let permuted_v = acquire(
                &permuted_context,
                &permuted_actions.actions,
                &MetricRequest::single(AtomicMetricKey::EndpointVIncidentWeightRank),
                false,
            )?;
            let v_id = AtomicMetricKey::EndpointVIncidentWeightRank.definition().id;
            for action in actions.actions.iter() {
                let mapped = map_edge(action.edge, &relabeled_state.permutation.forward);
                negative.exact_value_relabeling_failures += u64::from(
                    original_v
                        .observation(v_id, action.edge)
                        .ok_or(B2dAuditError::Metric)?
                        .value
                        != permuted_v
                            .observation(v_id, mapped)
                            .ok_or(B2dAuditError::Metric)?
                            .value,
                );
            }
            negative.action_preorder_relabeling_failures += u64::from(
                metric_tiers(
                    &actions.actions,
                    &original_v,
                    AtomicMetricKey::EndpointVIncidentWeightRank,
                    Some(&relabeled_state.permutation.forward),
                )? != metric_tiers(
                    &permuted_actions.actions,
                    &permuted_v,
                    AtomicMetricKey::EndpointVIncidentWeightRank,
                    None,
                )?,
            );
        }
        for relabeled_state in &mut relabeled {
            let mapped = map_edge(entry.selected_action, &relabeled_state.permutation.forward);
            relabeled_state.state = transition(
                &relabeled_state.instance,
                std::mem::replace(
                    &mut relabeled_state.state,
                    PartialTourState::initial(&relabeled_state.instance),
                ),
                mapped,
            )?;
        }
        state = transition(instance, state, entry.selected_action)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn audit_tie_refinement(
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    entries: &[crate::loomlab::experiment::MetricDecisionTraceEntry],
    evaluator: &impl OptimalCompletionEvaluator,
    fold: FoldId,
    refinement: &mut BTreeMap<AtomicMetricKey, TieRefinementAudit>,
    fold_net: &mut BTreeMap<AtomicMetricKey, [i64; 4]>,
    tie_ceiling: &mut TieCeilingAudit,
) -> Result<(), B2dAuditError> {
    let mut state = PartialTourState::initial(instance);
    for entry in entries {
        let actions = admissible_actions(instance, &state).map_err(|_| B2dAuditError::Execution)?;
        let primary_top = entry.action_preorder.top_tier();
        let primary_action = *primary_top.iter().min().ok_or(B2dAuditError::Execution)?;
        let survivors = evaluator
            .count_surviving_optima(instance, &state)
            .map_err(|_| B2dAuditError::Oracle)?
            .ok_or(B2dAuditError::Oracle)?;
        let context = DecisionContext {
            instance,
            state: &state,
            representations,
        };
        let request =
            MetricRequest::new(SYMMETRIC_METRICS.to_vec()).map_err(|_| B2dAuditError::Metric)?;
        let bundle = acquire(&context, &actions.actions, &request, false)?;
        let mut signatures = Vec::new();
        let mut any_singleton = false;
        let mut any_partial = false;
        for metric in SYMMETRIC_METRICS {
            let audit = refinement.get_mut(&metric).unwrap();
            audit.primary_decisions += 1;
            if primary_top.len() <= 1 {
                continue;
            }
            audit.ambiguous_primary_decisions += 1;
            audit.top_tier_actions_before += primary_top.len() as u64;
            let id = metric.definition().id;
            let best = primary_top
                .iter()
                .map(|edge| bundle.observation(id, *edge).ok_or(B2dAuditError::Metric))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .map(|observation| &observation.value)
                .min()
                .ok_or(B2dAuditError::Metric)?
                .clone();
            let refined_top = primary_top
                .iter()
                .copied()
                .filter(|edge| {
                    bundle
                        .observation(id, *edge)
                        .is_some_and(|observation| observation.value == best)
                })
                .collect::<Vec<_>>();
            audit.top_tier_actions_after += refined_top.len() as u64;
            let refined_action = *refined_top.iter().min().ok_or(B2dAuditError::Metric)?;
            audit.selected_action_changed += u64::from(refined_action != primary_action);
            any_singleton |= refined_top.len() == 1;
            any_partial |= refined_top.len() < primary_top.len();
            if survivors > 0 {
                let primary_support = evaluator
                    .classify_action(instance, &state, primary_action)
                    .map_err(|_| B2dAuditError::Oracle)?
                    .preserves_an_optimum();
                let refined_support = evaluator
                    .classify_action(instance, &state, refined_action)
                    .map_err(|_| B2dAuditError::Oracle)?
                    .preserves_an_optimum();
                match (refined_support, primary_support) {
                    (true, false) => {
                        audit.refinement_rescues += 1;
                        fold_net.get_mut(&metric).unwrap()[usize::from(fold.0)] += 1;
                    }
                    (false, true) => {
                        audit.refinement_harms += 1;
                        fold_net.get_mut(&metric).unwrap()[usize::from(fold.0)] -= 1;
                    }
                    (true, true) => audit.both_preserve += 1,
                    (false, false) => audit.neither_preserves += 1,
                }
            }
        }
        if primary_top.len() > 1 {
            tie_ceiling.primary_tied_action_sets += 1;
            for edge in primary_top {
                signatures.push(
                    SYMMETRIC_METRICS
                        .iter()
                        .map(|metric| {
                            bundle
                                .observation(metric.definition().id, *edge)
                                .map(|observation| observation.value.clone())
                                .ok_or(B2dAuditError::Metric)
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                );
            }
            let basis_indistinguishable = signatures.windows(2).all(|pair| pair[0] == pair[1]);
            if basis_indistinguishable {
                tie_ceiling.current_basis_indistinguishable_sets += 1;
            } else if any_singleton {
                tie_ceiling.singleton_refinements += 1;
            } else if any_partial {
                tie_ceiling.partially_refined_sets += 1;
            }
        }
        state = transition(instance, state, entry.selected_action)?;
    }
    Ok(())
}

fn acquire(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
    cache_enabled: bool,
) -> Result<MetricObservationBundle, B2dAuditError> {
    let engine = MetricAcquisitionEngine::new(if cache_enabled {
        MetricObservationCache::enabled()
    } else {
        MetricObservationCache::disabled()
    });
    let quote = engine
        .quote(context, actions, request)
        .map_err(|_| B2dAuditError::Metric)?;
    Ok(engine
        .begin(context, actions, request, quote)
        .map_err(|_| B2dAuditError::Metric)?
        .bundle()
        .clone())
}

fn acquire_cold_and_warm(
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    request: &MetricRequest,
) -> Result<(MetricObservationBundle, MetricObservationBundle), B2dAuditError> {
    let mut engine = MetricAcquisitionEngine::new(MetricObservationCache::enabled());
    let quote = engine
        .quote(context, actions, request)
        .map_err(|_| B2dAuditError::Metric)?;
    let transaction = engine
        .begin(context, actions, request, quote)
        .map_err(|_| B2dAuditError::Metric)?;
    let cold = transaction.bundle().clone();
    engine.commit(transaction);
    let quote = engine
        .quote(context, actions, request)
        .map_err(|_| B2dAuditError::Metric)?;
    let warm = engine
        .begin(context, actions, request, quote)
        .map_err(|_| B2dAuditError::Metric)?
        .bundle()
        .clone();
    Ok((cold, warm))
}

fn metric_tiers(
    actions: &[AdmissibleEdge],
    bundle: &MetricObservationBundle,
    metric: AtomicMetricKey,
    map: Option<&[u16]>,
) -> Result<Vec<Vec<CanonicalEdgeId>>, B2dAuditError> {
    let mut tiers = BTreeMap::<ExactMetricValue, Vec<CanonicalEdgeId>>::new();
    for action in actions {
        let value = bundle
            .observation(metric.definition().id, action.edge)
            .ok_or(B2dAuditError::Metric)?
            .value
            .clone();
        let edge = map.map_or(action.edge, |map| map_edge(action.edge, map));
        tiers.entry(value).or_default().push(edge);
    }
    Ok(tiers
        .into_values()
        .map(|mut tier| {
            tier.sort_unstable();
            tier
        })
        .collect())
}

fn run_trace(
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    policy: DecisionPolicy,
    budget: ExecutorBudget,
) -> Result<DecisionTrace, B2dAuditError> {
    let ranker = ExactPolicyRanker::new(policy, false).map_err(|_| B2dAuditError::Execution)?;
    match execute_single_trajectory(
        instance,
        representations,
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget,
        },
    ) {
        ExecutorOutcome::Completed { trace, .. } => Ok(trace),
        _ => Err(B2dAuditError::Execution),
    }
}

fn transition(
    instance: &TspExecutorInstance,
    state: PartialTourState,
    edge: CanonicalEdgeId,
) -> Result<PartialTourState, B2dAuditError> {
    let actions = admissible_actions(instance, &state).map_err(|_| B2dAuditError::Execution)?;
    let action = actions
        .actions
        .iter()
        .find(|action| action.edge == edge)
        .copied()
        .ok_or(B2dAuditError::Execution)?;
    apply_transition(instance, state, action)
        .map(|(state, _)| state)
        .map_err(|_| B2dAuditError::Execution)
}

fn pending_report_hash() -> StableB2dReportHash {
    StableB2dReportHash(semantic_identity("loom.lab.atomic.b2d-report", "pending"))
}

fn report_hash(
    report: &B2dSymmetricMetricAuditReport,
) -> Result<StableB2dReportHash, B2dAuditError> {
    let mut canonical = report.clone();
    canonical.report_hash = pending_report_hash();
    let bytes = serde_json::to_vec(&canonical).map_err(|_| B2dAuditError::Serialization)?;
    let mut hash = writer("loom.lab.atomic.b2d-report-v1");
    hash.write_u64(bytes.len() as u64);
    hash.write_str(std::str::from_utf8(&bytes).map_err(|_| B2dAuditError::Serialization)?);
    Ok(StableB2dReportHash(hash.finish()))
}

pub fn verify_b2d_symmetric_metric_audit(
    report: &B2dSymmetricMetricAuditReport,
) -> Result<(), B2dAuditError> {
    if report.schema_version != 1
        || report.manifest.schema_version != 1
        || report.manifest.state_count != 1_600
        || report.manifest.edge_observation_count != 26_161
        || report.manifest.relabelings_per_instance != 5
        || report.symmetry.len() != 4
        || report.trajectories.len() != 4
        || report.tie_refinement.len() != 4
        || report.adversarial_instances_read != 0
        || report.sealed_instances_read != 0
        || report.policy_promoted
        || report.review_disposition != review_disposition(&report.tie_refinement)
        || report.negative_control.metric
            != Some(AtomicMetricKey::EndpointVIncidentWeightRank.definition().id)
        || report.negative_control.exact_value_relabeling_failures == 0
        || report.report_hash != report_hash(report)?
    {
        return Err(B2dAuditError::Validation);
    }
    for (index, metric) in SYMMETRIC_METRICS.into_iter().enumerate() {
        let audit = &report.symmetry[index];
        if audit.metric != metric.definition().id
            || audit.metric_name != metric.name()
            || audit.endpoint_swap_failures != 0
            || audit.exact_value_relabeling_failures != 0
            || audit.action_preorder_relabeling_failures != 0
            || audit.cache_equivalence_failures != 0
        {
            return Err(B2dAuditError::Validation);
        }
        if report.trajectories[index].metric != metric.definition().id
            || report.tie_refinement[index].secondary_metric != metric.definition().id
            || report.tie_refinement[index].primary_decisions != 1_600
        {
            return Err(B2dAuditError::Validation);
        }
    }
    if report
        .trajectories
        .iter()
        .any(|audit| audit.budget_exhaustions != 0 || audit.invariant_failures != 0)
    {
        return Err(B2dAuditError::Validation);
    }
    let classified_ties = report
        .tie_ceiling
        .current_basis_indistinguishable_sets
        .checked_add(report.tie_ceiling.partially_refined_sets)
        .and_then(|value| value.checked_add(report.tie_ceiling.singleton_refinements))
        .ok_or(B2dAuditError::Validation)?;
    if classified_ties != report.tie_ceiling.primary_tied_action_sets
        || report.tie_ceiling.certified_automorphic_sets != 0
        || report.tie_ceiling.unresolved_invariant_ties
            != report.tie_ceiling.current_basis_indistinguishable_sets
    {
        return Err(B2dAuditError::Validation);
    }
    Ok(())
}

fn review_disposition(audits: &[TieRefinementAudit]) -> B2dReviewDisposition {
    if audits.iter().any(|audit| {
        audit.refinement_rescues > audit.refinement_harms
            && audit.folds_with_positive_net_rescue.0 == 0b1111
            && audit.folds_with_negative_net_rescue.0 == 0
            && audit.top_tier_actions_after < audit.top_tier_actions_before
    }) {
        B2dReviewDisposition::SymmetricMetricUsefulAndStable
    } else if audits
        .iter()
        .any(|audit| audit.refinement_rescues > audit.refinement_harms)
    {
        B2dReviewDisposition::SymmetricMetricsFoldUnstable
    } else {
        B2dReviewDisposition::SymmetricMetricsDoNotResolveTies
    }
}

fn checked_add(left: u64, right: u64) -> Result<u64, B2dAuditError> {
    left.checked_add(right).ok_or(B2dAuditError::Overflow)
}

fn map_trajectory_error(_: MetricTrajectoryError) -> B2dAuditError {
    B2dAuditError::Execution
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b2d_rejects_non_structural_profiles_before_corpus_execution() {
        assert_eq!(
            build_b2d_symmetric_metric_audit(
                &TspCorpusConfig::ci_smoke(),
                ExecutorBudget::default()
            ),
            Err(B2dAuditError::Corpus)
        );
    }

    #[test]
    fn report_verifier_rejects_symmetry_and_hash_tampering() {
        let mut report = B2dSymmetricMetricAuditReport {
            schema_version: 1,
            manifest: MetricSymmetryAuditManifest {
                schema_version: 1,
                discovery_corpus_hash: StableCorpusHash(semantic_identity("test", "corpus")),
                state_count: 1_600,
                edge_observation_count: 26_161,
                relabelings_per_instance: 5,
                state_corpus_hash: semantic_identity("test", "states"),
            },
            fold_manifest_hash: crate::loomlab::fingerprint::StableFoldManifestHash(
                semantic_identity("test", "folds"),
            ),
            symmetry: SYMMETRIC_METRICS
                .into_iter()
                .map(|metric| SymmetryMetricAudit {
                    metric: metric.definition().id,
                    metric_name: metric.name(),
                    endpoint_swap_failures: 0,
                    exact_value_relabeling_failures: 0,
                    action_preorder_relabeling_failures: 0,
                    cache_equivalence_failures: 0,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            negative_control: NegativeControlAudit {
                metric: Some(AtomicMetricKey::EndpointVIncidentWeightRank.definition().id),
                exact_value_relabeling_failures: 1,
                action_preorder_relabeling_failures: 1,
            },
            trajectories: SYMMETRIC_METRICS
                .into_iter()
                .map(|metric| TrajectoryAccumulator::default().finish(metric))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            tie_refinement: SYMMETRIC_METRICS
                .into_iter()
                .map(|metric| TieRefinementAudit {
                    secondary_metric: metric.definition().id,
                    primary_decisions: 1_600,
                    ambiguous_primary_decisions: 0,
                    top_tier_actions_before: 0,
                    top_tier_actions_after: 0,
                    selected_action_changed: 0,
                    refinement_rescues: 0,
                    refinement_harms: 0,
                    both_preserve: 0,
                    neither_preserves: 0,
                    folds_with_positive_net_rescue: FoldBitSet(0),
                    folds_with_negative_net_rescue: FoldBitSet(0),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            tie_ceiling: TieCeilingAudit::default(),
            review_disposition: B2dReviewDisposition::SymmetricMetricsDoNotResolveTies,
            adversarial_instances_read: 0,
            sealed_instances_read: 0,
            policy_promoted: false,
            report_hash: pending_report_hash(),
        };
        report.report_hash = report_hash(&report).unwrap();
        assert!(verify_b2d_symmetric_metric_audit(&report).is_ok());
        report.symmetry[0].endpoint_swap_failures = 1;
        report.report_hash = report_hash(&report).unwrap();
        assert_eq!(
            verify_b2d_symmetric_metric_audit(&report),
            Err(B2dAuditError::Validation)
        );
        report.symmetry[0].endpoint_swap_failures = 0;
        report.trajectories[0].metric = AtomicMetricKey::CandidateEdgeWeight.definition().id;
        report.report_hash = report_hash(&report).unwrap();
        assert_eq!(
            verify_b2d_symmetric_metric_audit(&report),
            Err(B2dAuditError::Validation)
        );
    }
}
