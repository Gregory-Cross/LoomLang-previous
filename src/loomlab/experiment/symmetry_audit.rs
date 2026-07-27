use crate::loomlab::atomic_metric::{
    AdmissibleEdge, AtomicMetricKey, AvailableRepresentationBundle, CanonicalEdgeId,
    DecisionContext, DecisionPolicy, DecisionTrace, DeterministicSelectedMinimumSpanningTree,
    ExactMetricValue, ExactPolicyRanker, ExecutorBudget, ExecutorConfig, ExecutorOutcome,
    MetricAcquisitionEngine, MetricDirection, MetricObservationCache, MetricRequest, MetricTerm,
    PartialTourState, SearchMode, TspExecutorInstance, admissible_actions, apply_transition,
    execute_single_trajectory,
};
use crate::loomlab::fingerprint::{
    SemanticStateFingerprint, StableProblemHash, StableSymmetryAuditHash, semantic_identity, writer,
};
use crate::loomlab::representation::{SymmetricDistanceMatrix, WeightedEdge};
use crate::loomlab::tsp::{
    CorpusPartition, TspCorpusConfig, TspInstanceFamily, hash_matrix, load_for_induction,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeEndpointOrientation {
    SemanticallyOriented,
    CanonicalSerializationOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelabelingKind {
    Identity,
    Reversal,
    CyclicRotation,
    StableFingerprintPermutation,
    FixedDerangement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepresentationEquivariance {
    ExactRepresentativeMatch,
    EquivalentButDifferentRepresentative,
    SemanticMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelabelingFailureCause {
    RepresentationRepresentativeSensitivity,
    SemanticMetricSensitivity,
    CanonicalTieBreakSensitivity,
    ExecutionEquivarianceFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditedPolicy {
    AllTied,
    BestSingleReplacementSlack,
    BestAggregatePair,
}

impl AuditedPolicy {
    pub const ALL: [Self; 3] = [
        Self::AllTied,
        Self::BestSingleReplacementSlack,
        Self::BestAggregatePair,
    ];

    pub fn decision_policy(self) -> DecisionPolicy {
        let replacement = MetricTerm::new(
            AtomicMetricKey::SelectedMstReplacementSlack,
            MetricDirection::Minimize,
        );
        match self {
            Self::AllTied => DecisionPolicy::AllTied,
            Self::BestSingleReplacementSlack => DecisionPolicy::Single { term: replacement },
            Self::BestAggregatePair => DecisionPolicy::Lexicographic2 {
                primary: replacement,
                secondary: MetricTerm::new(
                    AtomicMetricKey::EndpointVIncidentWeightRank,
                    MetricDirection::Minimize,
                ),
            },
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct RelabelingFailureCounts {
    pub representation_representative_sensitivity: u64,
    pub semantic_metric_sensitivity: u64,
    pub canonical_tie_break_sensitivity: u64,
    pub execution_equivariance_failure: u64,
}

impl RelabelingFailureCounts {
    fn record(&mut self, cause: RelabelingFailureCause) {
        match cause {
            RelabelingFailureCause::RepresentationRepresentativeSensitivity => {
                self.representation_representative_sensitivity += 1;
            }
            RelabelingFailureCause::SemanticMetricSensitivity => {
                self.semantic_metric_sensitivity += 1;
            }
            RelabelingFailureCause::CanonicalTieBreakSensitivity => {
                self.canonical_tie_break_sensitivity += 1;
            }
            RelabelingFailureCause::ExecutionEquivarianceFailure => {
                self.execution_equivariance_failure += 1;
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct MetricEquivarianceAudit {
    pub exact_value_matches: u64,
    pub exact_value_failures: u64,
    pub preorder_matches: u64,
    pub mismatched_values_but_equivalent_preorders: u64,
    pub preorder_failures: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyRelabelingAudit {
    pub policy: AuditedPolicy,
    pub instances: u32,
    pub relabelings_per_instance: u16,
    pub exact_tour_invariance: u64,
    pub exact_cost_invariance: u64,
    pub decision_trace_equivariance: u64,
    pub action_preorder_equivariance: u64,
    pub representative_changes: u64,
    pub outcome_changes: u64,
    pub metric: MetricEquivarianceAudit,
    pub failures: RelabelingFailureCounts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RelabelingCaseAudit {
    pub problem: StableProblemHash,
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub relabeling: RelabelingKind,
    pub policy: AuditedPolicy,
    pub representation: RepresentationEquivariance,
    pub representative_edge_symmetric_difference: u16,
    pub exact_tour_invariant: bool,
    pub exact_cost_invariant: bool,
    pub decision_trace_equivariant: bool,
    pub action_preorder_equivariant: bool,
    pub metric: MetricEquivarianceAudit,
    pub causes: Box<[RelabelingFailureCause]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EndpointSwapWitness {
    pub problem: StableProblemHash,
    pub state: SemanticStateFingerprint,
    pub edge: CanonicalEdgeId,
    pub endpoint_u_rank: ExactMetricValue,
    pub endpoint_v_rank: ExactMetricValue,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct EndpointSwapAudit {
    pub states_observed: u64,
    pub edges_observed: u64,
    pub asymmetric_observations: u64,
    pub instances_with_asymmetry: u32,
    pub first_witness: Option<EndpointSwapWitness>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectedMstUniqueness {
    Unique {
        minimum_non_tree_replacement_slack: u64,
    },
    NonUnique {
        zero_slack_witness: CanonicalEdgeId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ZeroSlackExchangeWitness {
    pub entering_edge: CanonicalEdgeId,
    pub removable_edges: Box<[CanonicalEdgeId]>,
    pub affected_vertices: Box<[u16]>,
    pub maximum_degree_before: u16,
    pub maximum_degree_after: u16,
    pub leaf_count_before: u16,
    pub leaf_count_after: u16,
    pub diameter_before: u16,
    pub diameter_after: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LocalMstAmbiguity {
    pub zero_slack_non_tree_edges: u32,
    pub exchangeable_tree_edges: u32,
    pub total_exchange_witnesses: u32,
    pub affected_vertex_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MaximallyEdgeDivergentMstWitness {
    pub canonical_weight: u64,
    pub alternative_weight: u64,
    pub shared_edges: u16,
    pub removed_edges: Box<[CanonicalEdgeId]>,
    pub introduced_edges: Box<[CanonicalEdgeId]>,
    pub symmetric_difference_size: u16,
    pub maximum_degree_canonical: u16,
    pub maximum_degree_alternative: u16,
    pub leaf_count_canonical: u16,
    pub leaf_count_alternative: u16,
    pub diameter_canonical: u16,
    pub diameter_alternative: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MstAmbiguityInstanceAudit {
    pub problem: StableProblemHash,
    pub family: TspInstanceFamily,
    pub city_count: u16,
    pub uniqueness: SelectedMstUniqueness,
    pub local: LocalMstAmbiguity,
    pub exchanges: Box<[ZeroSlackExchangeWitness]>,
    pub maximally_edge_divergent: MaximallyEdgeDivergentMstWitness,
    pub relabelings: u32,
    pub exact_representative_matches: u32,
    pub equivalent_representative_changes: u32,
    pub invalid_or_weight_mismatches: u32,
    pub maximum_relabeling_edge_symmetric_difference: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum B35AdvancementGate {
    PassedSymmetryAudit,
    RejectedEndpointSerializationSensitivity,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct B35SymmetryAuditReport {
    pub schema_version: u32,
    pub discovery_corpus_hash: crate::loomlab::fingerprint::StableCorpusHash,
    pub endpoint_orientation: EdgeEndpointOrientation,
    pub endpoint_swap: EndpointSwapAudit,
    pub policies: Box<[PolicyRelabelingAudit]>,
    pub relabeling_cases: Box<[RelabelingCaseAudit]>,
    pub mst_ambiguity: Box<[MstAmbiguityInstanceAudit]>,
    pub gate: B35AdvancementGate,
    pub b35b_authorized: bool,
    pub replication_manifest_authorized: bool,
    pub report_hash: StableSymmetryAuditHash,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SymmetryAuditError {
    #[error("B3.5 can access only structural-v2 discovery data")]
    Corpus,
    #[error("a relabeling was not a valid instance isomorphism")]
    Relabeling,
    #[error("selected-MST ambiguity analysis failed")]
    Mst,
    #[error("a frozen policy failed during symmetry audit")]
    Execution,
    #[error("metric equivariance acquisition failed")]
    Metric,
    #[error("audit serialization failed")]
    Serialization,
}

#[derive(Clone)]
pub(crate) struct CityPermutation {
    pub(crate) kind: RelabelingKind,
    pub(crate) forward: Box<[u16]>,
    pub(crate) inverse: Box<[u16]>,
}

struct AuditedExecution {
    tour: crate::loomlab::atomic_metric::HamiltonianTour,
    trace: DecisionTrace,
}

/// Implements `impl:LAB-ATOMIC-SYMMETRY-AUDIT` and
/// `impl:LAB-ATOMIC-B35-REPLICATION-GATE`.
pub fn build_b35_symmetry_audit(
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
) -> Result<B35SymmetryAuditReport, SymmetryAuditError> {
    if config.profile != crate::loomlab::tsp::CorpusProfile::StructuralExtremesV2 {
        return Err(SymmetryAuditError::Corpus);
    }
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| SymmetryAuditError::Corpus)?;
    if corpus.instances.len() != 200 {
        return Err(SymmetryAuditError::Corpus);
    }
    let mut endpoint_swap = EndpointSwapAudit::default();
    let mut cases = Vec::new();
    let mut mst_audits = Vec::new();
    let mut policy_totals = AuditedPolicy::ALL
        .into_iter()
        .map(|policy| {
            (
                policy,
                PolicyRelabelingAudit {
                    policy,
                    instances: corpus.instances.len() as u32,
                    relabelings_per_instance: 5,
                    exact_tour_invariance: 0,
                    exact_cost_invariance: 0,
                    decision_trace_equivariance: 0,
                    action_preorder_equivariance: 0,
                    representative_changes: 0,
                    outcome_changes: 0,
                    metric: MetricEquivarianceAudit::default(),
                    failures: RelabelingFailureCounts::default(),
                },
            )
        })
        .collect::<BTreeMap<_, _>>();

    for corpus_instance in corpus.instances.iter() {
        let original = TspExecutorInstance::new(corpus_instance.instance.matrix.clone())
            .map_err(|_| SymmetryAuditError::Execution)?;
        let original_mst = DeterministicSelectedMinimumSpanningTree::current_prim(&original)
            .map_err(|_| SymmetryAuditError::Mst)?;
        let original_representations =
            AvailableRepresentationBundle::default().with_selected_mst(original_mst.clone());
        let permutations =
            relabeling_suite(corpus_instance.problem_hash, original.matrix.city_count);
        let mut executions = BTreeMap::new();
        for policy in AuditedPolicy::ALL {
            executions.insert(
                policy,
                run_policy(
                    &original,
                    &original_representations,
                    policy.decision_policy(),
                    budget,
                )?,
            );
        }
        audit_endpoint_swaps(
            corpus_instance.problem_hash,
            &original,
            &original_representations,
            &executions[&AuditedPolicy::BestAggregatePair].trace,
            &mut endpoint_swap,
        )?;

        let mut mst_audit = audit_mst_ambiguity(
            corpus_instance.problem_hash,
            corpus_instance.family,
            &original,
            &original_mst,
        )?;
        for permutation in permutations {
            let permuted_matrix = permute_matrix(&original.matrix, &permutation)?;
            let permuted = TspExecutorInstance::new(permuted_matrix)
                .map_err(|_| SymmetryAuditError::Relabeling)?;
            verify_isomorphism(&original, &permuted, &permutation)?;
            let permuted_mst = DeterministicSelectedMinimumSpanningTree::current_prim(&permuted)
                .map_err(|_| SymmetryAuditError::Mst)?;
            let (representation, representative_difference) =
                compare_representatives(&original_mst, &permuted_mst, &permutation);
            mst_audit.relabelings += 1;
            mst_audit.maximum_relabeling_edge_symmetric_difference = mst_audit
                .maximum_relabeling_edge_symmetric_difference
                .max(representative_difference);
            match representation {
                RepresentationEquivariance::ExactRepresentativeMatch => {
                    mst_audit.exact_representative_matches += 1;
                }
                RepresentationEquivariance::EquivalentButDifferentRepresentative => {
                    mst_audit.equivalent_representative_changes += 1;
                }
                RepresentationEquivariance::SemanticMismatch => {
                    mst_audit.invalid_or_weight_mismatches += 1;
                }
            }
            let permuted_representations =
                AvailableRepresentationBundle::default().with_selected_mst(permuted_mst);
            for policy in AuditedPolicy::ALL {
                let original_execution = &executions[&policy];
                let permuted_execution = run_policy(
                    &permuted,
                    &permuted_representations,
                    policy.decision_policy(),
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
                let tour_equivalent = cycles_equivalent(
                    &original_execution.tour.ordered_cities,
                    &inverse_map_tour(&permuted_execution.tour.ordered_cities, &permutation),
                );
                let cost_equivalent = original_execution.tour.cost == permuted_execution.tour.cost;
                let metric = audit_metric_equivariance(
                    &original,
                    &original_representations,
                    &original_execution.trace,
                    &permuted,
                    &permuted_representations,
                    &permuted_execution.trace,
                    &permutation,
                    &policy.decision_policy(),
                )?;
                let mut causes = BTreeSet::new();
                if representation
                    == RepresentationEquivariance::EquivalentButDifferentRepresentative
                {
                    causes.insert(RelabelingFailureCause::RepresentationRepresentativeSensitivity);
                }
                if representation == RepresentationEquivariance::SemanticMismatch {
                    causes.insert(RelabelingFailureCause::ExecutionEquivarianceFailure);
                }
                if metric.preorder_failures != 0
                    && representation == RepresentationEquivariance::ExactRepresentativeMatch
                {
                    causes.insert(RelabelingFailureCause::SemanticMetricSensitivity);
                }
                if metric.preorder_failures == 0 && !trace_equivariant {
                    causes.insert(RelabelingFailureCause::CanonicalTieBreakSensitivity);
                }
                if preorder_equivariant
                    && trace_equivariant
                    && (!tour_equivalent || !cost_equivalent)
                {
                    causes.insert(RelabelingFailureCause::ExecutionEquivarianceFailure);
                }
                let total = policy_totals.get_mut(&policy).expect("audited policy");
                total.exact_tour_invariance += u64::from(tour_equivalent);
                total.exact_cost_invariance += u64::from(cost_equivalent);
                total.decision_trace_equivariance += u64::from(trace_equivariant);
                total.action_preorder_equivariance += u64::from(preorder_equivariant);
                total.representative_changes += u64::from(
                    representation
                        == RepresentationEquivariance::EquivalentButDifferentRepresentative,
                );
                total.outcome_changes += u64::from(!tour_equivalent || !cost_equivalent);
                total.metric.exact_value_matches += metric.exact_value_matches;
                total.metric.exact_value_failures += metric.exact_value_failures;
                total.metric.preorder_matches += metric.preorder_matches;
                total.metric.mismatched_values_but_equivalent_preorders +=
                    metric.mismatched_values_but_equivalent_preorders;
                total.metric.preorder_failures += metric.preorder_failures;
                for &cause in &causes {
                    total.failures.record(cause);
                }
                cases.push(RelabelingCaseAudit {
                    problem: corpus_instance.problem_hash,
                    family: corpus_instance.family,
                    city_count: original.matrix.city_count,
                    relabeling: permutation.kind,
                    policy,
                    representation,
                    representative_edge_symmetric_difference: representative_difference,
                    exact_tour_invariant: tour_equivalent,
                    exact_cost_invariant: cost_equivalent,
                    decision_trace_equivariant: trace_equivariant,
                    action_preorder_equivariant: preorder_equivariant,
                    metric,
                    causes: causes.into_iter().collect::<Vec<_>>().into_boxed_slice(),
                });
            }
        }
        mst_audits.push(mst_audit);
    }

    cases.sort_unstable_by_key(|case| (case.problem, case.relabeling, case.policy));
    mst_audits.sort_unstable_by_key(|audit| audit.problem);
    let endpoint_sensitive = endpoint_swap.asymmetric_observations != 0
        || policy_totals[&AuditedPolicy::BestAggregatePair]
            .failures
            .semantic_metric_sensitivity
            != 0;
    let gate = if endpoint_sensitive {
        B35AdvancementGate::RejectedEndpointSerializationSensitivity
    } else {
        B35AdvancementGate::PassedSymmetryAudit
    };
    let mut report = B35SymmetryAuditReport {
        schema_version: 1,
        discovery_corpus_hash: corpus.identity.corpus_hash,
        endpoint_orientation: EdgeEndpointOrientation::CanonicalSerializationOnly,
        endpoint_swap,
        policies: AuditedPolicy::ALL
            .into_iter()
            .map(|policy| policy_totals.remove(&policy).expect("audited policy"))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        relabeling_cases: cases.into_boxed_slice(),
        mst_ambiguity: mst_audits.into_boxed_slice(),
        gate,
        b35b_authorized: gate == B35AdvancementGate::PassedSymmetryAudit,
        replication_manifest_authorized: gate == B35AdvancementGate::PassedSymmetryAudit,
        report_hash: StableSymmetryAuditHash(semantic_identity(
            "loom.lab.atomic.b35-symmetry-report",
            "pending",
        )),
    };
    report.report_hash = symmetry_report_hash(&report)?;
    Ok(report)
}

pub(crate) fn relabeling_suite(
    problem: StableProblemHash,
    city_count: u16,
) -> [CityPermutation; 5] {
    let n = usize::from(city_count);
    let identity = (0..city_count).collect::<Vec<_>>();
    let reversal = (0..city_count).map(|city| city_count - 1 - city).collect();
    let rotation = (0..city_count)
        .map(|city| (city + 1) % city_count)
        .collect();
    let mut keyed = (0..city_count)
        .map(|city| {
            let mut hash = writer("loom.lab.atomic.b35-stable-city-permutation-v1");
            problem.0.write_canonical(&mut hash);
            hash.write_u32(u32::from(city));
            (hash.finish(), city)
        })
        .collect::<Vec<_>>();
    keyed.sort_unstable();
    let mut stable = vec![0_u16; n];
    for (new, &(_, old)) in keyed.iter().enumerate() {
        stable[usize::from(old)] = new as u16;
    }
    let derangement = (0..city_count)
        .map(|city| (city + 2) % city_count)
        .collect::<Vec<_>>();
    [
        permutation(RelabelingKind::Identity, identity),
        permutation(RelabelingKind::Reversal, reversal),
        permutation(RelabelingKind::CyclicRotation, rotation),
        permutation(RelabelingKind::StableFingerprintPermutation, stable),
        permutation(RelabelingKind::FixedDerangement, derangement),
    ]
}

fn permutation(kind: RelabelingKind, forward: Vec<u16>) -> CityPermutation {
    let mut inverse = vec![0_u16; forward.len()];
    for (old, &new) in forward.iter().enumerate() {
        inverse[usize::from(new)] = old as u16;
    }
    CityPermutation {
        kind,
        forward: forward.into_boxed_slice(),
        inverse: inverse.into_boxed_slice(),
    }
}

pub(crate) fn permute_matrix(
    matrix: &SymmetricDistanceMatrix,
    permutation: &CityPermutation,
) -> Result<SymmetricDistanceMatrix, SymmetryAuditError> {
    let n = usize::from(matrix.city_count);
    if permutation.forward.len() != n || permutation.inverse.len() != n {
        return Err(SymmetryAuditError::Relabeling);
    }
    let source =
        TspExecutorInstance::new(matrix.clone()).map_err(|_| SymmetryAuditError::Relabeling)?;
    let mut upper = Vec::with_capacity(n * (n - 1) / 2);
    for left in 0..matrix.city_count {
        for right in (left + 1)..matrix.city_count {
            let old_left = permutation.inverse[usize::from(left)];
            let old_right = permutation.inverse[usize::from(right)];
            upper.push(
                source
                    .edge_cost(CanonicalEdgeId::new(old_left, old_right).unwrap())
                    .ok_or(SymmetryAuditError::Relabeling)?,
            );
        }
    }
    Ok(SymmetricDistanceMatrix {
        city_count: matrix.city_count,
        content_hash: hash_matrix(matrix.city_count, &upper),
        upper_triangle: upper.into_boxed_slice(),
    })
}

pub(crate) fn verify_isomorphism(
    original: &TspExecutorInstance,
    permuted: &TspExecutorInstance,
    permutation: &CityPermutation,
) -> Result<(), SymmetryAuditError> {
    for edge in &original.canonical_edges {
        let mapped = map_edge(*edge, &permutation.forward);
        if original.edge_cost(*edge) != permuted.edge_cost(mapped) {
            return Err(SymmetryAuditError::Relabeling);
        }
    }
    Ok(())
}

fn run_policy(
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    policy: DecisionPolicy,
    budget: ExecutorBudget,
) -> Result<AuditedExecution, SymmetryAuditError> {
    let ranker =
        ExactPolicyRanker::new(policy, false).map_err(|_| SymmetryAuditError::Execution)?;
    match execute_single_trajectory(
        instance,
        representations,
        &ranker,
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget,
        },
    ) {
        ExecutorOutcome::Completed { tour, trace, .. } => Ok(AuditedExecution { tour, trace }),
        _ => Err(SymmetryAuditError::Execution),
    }
}

pub(crate) fn map_edge(edge: CanonicalEdgeId, map: &[u16]) -> CanonicalEdgeId {
    CanonicalEdgeId::new(map[usize::from(edge.left)], map[usize::from(edge.right)]).unwrap()
}

pub(crate) fn compare_representatives(
    original: &DeterministicSelectedMinimumSpanningTree,
    permuted: &DeterministicSelectedMinimumSpanningTree,
    permutation: &CityPermutation,
) -> (RepresentationEquivariance, u16) {
    let original_edges = tree_edge_set(&original.tree.edges);
    let inverse_edges = permuted
        .tree
        .edges
        .iter()
        .map(|edge| {
            map_edge(
                CanonicalEdgeId::new(edge.left, edge.right).unwrap(),
                &permutation.inverse,
            )
        })
        .collect::<BTreeSet<_>>();
    let difference = original_edges.symmetric_difference(&inverse_edges).count() as u16;
    if original.tree.total_weight != permuted.tree.total_weight {
        (RepresentationEquivariance::SemanticMismatch, difference)
    } else if original_edges == inverse_edges {
        (RepresentationEquivariance::ExactRepresentativeMatch, 0)
    } else {
        (
            RepresentationEquivariance::EquivalentButDifferentRepresentative,
            difference,
        )
    }
}

pub(crate) fn trace_preorders_equivariant(
    original: &DecisionTrace,
    permuted: &DecisionTrace,
    permutation: &CityPermutation,
) -> bool {
    original.entries.len() == permuted.entries.len()
        && original
            .entries
            .iter()
            .zip(&permuted.entries)
            .all(|(left, right)| {
                left.action_preorder.tiers.len() == right.action_preorder.tiers.len()
                    && left
                        .action_preorder
                        .tiers
                        .iter()
                        .zip(&right.action_preorder.tiers)
                        .all(|(left_tier, right_tier)| {
                            let mut mapped = left_tier
                                .iter()
                                .map(|action| map_edge(action.edge, &permutation.forward))
                                .collect::<Vec<_>>();
                            let mut actual = right_tier
                                .iter()
                                .map(|action| action.edge)
                                .collect::<Vec<_>>();
                            mapped.sort_unstable();
                            actual.sort_unstable();
                            mapped == actual
                        })
            })
}

pub(crate) fn trace_actions_equivariant(
    original: &DecisionTrace,
    permuted: &DecisionTrace,
    permutation: &CityPermutation,
) -> bool {
    original.entries.len() == permuted.entries.len()
        && original
            .entries
            .iter()
            .zip(&permuted.entries)
            .all(|(left, right)| {
                map_edge(left.selected_action, &permutation.forward) == right.selected_action
            })
}

pub(crate) fn inverse_map_tour(tour: &[u16], permutation: &CityPermutation) -> Vec<u16> {
    tour.iter()
        .map(|&city| permutation.inverse[usize::from(city)])
        .collect()
}

pub(crate) fn cycles_equivalent(left: &[u16], right: &[u16]) -> bool {
    canonical_cycle(left) == canonical_cycle(right)
}

fn canonical_cycle(cities: &[u16]) -> Vec<u16> {
    let mut candidates = Vec::new();
    for orientation in [cities.to_vec(), cities.iter().copied().rev().collect()] {
        for offset in 0..orientation.len() {
            candidates.push(
                orientation[offset..]
                    .iter()
                    .chain(&orientation[..offset])
                    .copied()
                    .collect::<Vec<_>>(),
            );
        }
    }
    candidates.into_iter().min().unwrap_or_default()
}

fn policy_terms(policy: &DecisionPolicy) -> Vec<MetricTerm> {
    match policy {
        DecisionPolicy::AllTied => Vec::new(),
        DecisionPolicy::Single { term } => vec![*term],
        DecisionPolicy::Lexicographic2 { primary, secondary } => vec![*primary, *secondary],
    }
}

#[allow(clippy::too_many_arguments)]
fn audit_metric_equivariance(
    original: &TspExecutorInstance,
    original_representations: &AvailableRepresentationBundle,
    original_trace: &DecisionTrace,
    permuted: &TspExecutorInstance,
    permuted_representations: &AvailableRepresentationBundle,
    permuted_trace: &DecisionTrace,
    permutation: &CityPermutation,
    policy: &DecisionPolicy,
) -> Result<MetricEquivarianceAudit, SymmetryAuditError> {
    let terms = policy_terms(policy);
    let mut audit = MetricEquivarianceAudit::default();
    let mut original_state = PartialTourState::initial(original);
    let mut permuted_state = PartialTourState::initial(permuted);
    for (original_entry, permuted_entry) in
        original_trace.entries.iter().zip(&permuted_trace.entries)
    {
        if map_selected_edges(&original_state, &permutation.forward)
            != permuted_state.selected_edges.0.as_ref()
        {
            break;
        }
        let original_actions = admissible_actions(original, &original_state)
            .map_err(|_| SymmetryAuditError::Metric)?;
        let permuted_actions = admissible_actions(permuted, &permuted_state)
            .map_err(|_| SymmetryAuditError::Metric)?;
        let preorder_match = tiers_equivalent(
            &original_entry.action_preorder.tiers,
            &permuted_entry.action_preorder.tiers,
            &permutation.forward,
        );
        audit.preorder_matches += u64::from(preorder_match);
        audit.preorder_failures += u64::from(!preorder_match);
        let mut step_value_mismatch = false;
        for term in &terms {
            let key = term.key().ok_or(SymmetryAuditError::Metric)?;
            let original_bundle = acquire_bundle(
                original,
                &original_state,
                original_representations,
                &original_actions.actions,
                key,
            )?;
            let permuted_bundle = acquire_bundle(
                permuted,
                &permuted_state,
                permuted_representations,
                &permuted_actions.actions,
                key,
            )?;
            for action in original_actions.actions.iter() {
                let mapped = map_edge(action.edge, &permutation.forward);
                let left = original_bundle
                    .observation(term.metric, action.edge)
                    .ok_or(SymmetryAuditError::Metric)?;
                let right = permuted_bundle
                    .observation(term.metric, mapped)
                    .ok_or(SymmetryAuditError::Metric)?;
                if left.value == right.value {
                    audit.exact_value_matches += 1;
                } else {
                    audit.exact_value_failures += 1;
                    step_value_mismatch = true;
                }
            }
        }
        audit.mismatched_values_but_equivalent_preorders +=
            u64::from(step_value_mismatch && preorder_match);
        original_state =
            transition_for_trace(original, original_state, original_entry.selected_action)?;
        permuted_state =
            transition_for_trace(permuted, permuted_state, permuted_entry.selected_action)?;
    }
    Ok(audit)
}

fn map_selected_edges(state: &PartialTourState, map: &[u16]) -> Vec<CanonicalEdgeId> {
    let mut edges = state
        .selected_edges
        .0
        .iter()
        .map(|&edge| map_edge(edge, map))
        .collect::<Vec<_>>();
    edges.sort_unstable();
    edges
}

fn tiers_equivalent(
    left: &[Vec<AdmissibleEdge>],
    right: &[Vec<AdmissibleEdge>],
    map: &[u16],
) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            let mut left = left
                .iter()
                .map(|action| map_edge(action.edge, map))
                .collect::<Vec<_>>();
            let mut right = right.iter().map(|action| action.edge).collect::<Vec<_>>();
            left.sort_unstable();
            right.sort_unstable();
            left == right
        })
}

fn acquire_bundle(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
    representations: &AvailableRepresentationBundle,
    actions: &[AdmissibleEdge],
    metric: AtomicMetricKey,
) -> Result<crate::loomlab::atomic_metric::MetricObservationBundle, SymmetryAuditError> {
    let context = DecisionContext {
        instance,
        state,
        representations,
    };
    let engine = MetricAcquisitionEngine::new(MetricObservationCache::disabled());
    let request = MetricRequest::single(metric);
    let quote = engine
        .quote(&context, actions, &request)
        .map_err(|_| SymmetryAuditError::Metric)?;
    Ok(engine
        .begin(&context, actions, &request, quote)
        .map_err(|_| SymmetryAuditError::Metric)?
        .bundle()
        .clone())
}

fn transition_for_trace(
    instance: &TspExecutorInstance,
    state: PartialTourState,
    selected: CanonicalEdgeId,
) -> Result<PartialTourState, SymmetryAuditError> {
    let actions =
        admissible_actions(instance, &state).map_err(|_| SymmetryAuditError::Execution)?;
    let selected = actions
        .actions
        .iter()
        .find(|action| action.edge == selected)
        .cloned()
        .ok_or(SymmetryAuditError::Execution)?;
    apply_transition(instance, state, selected)
        .map(|(state, _)| state)
        .map_err(|_| SymmetryAuditError::Execution)
}

fn audit_endpoint_swaps(
    problem: StableProblemHash,
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    trace: &DecisionTrace,
    aggregate: &mut EndpointSwapAudit,
) -> Result<(), SymmetryAuditError> {
    let mut state = PartialTourState::initial(instance);
    let before = aggregate.asymmetric_observations;
    for entry in &trace.entries {
        let actions =
            admissible_actions(instance, &state).map_err(|_| SymmetryAuditError::Metric)?;
        let u = acquire_bundle(
            instance,
            &state,
            representations,
            &actions.actions,
            AtomicMetricKey::EndpointUIncidentWeightRank,
        )?;
        let v = acquire_bundle(
            instance,
            &state,
            representations,
            &actions.actions,
            AtomicMetricKey::EndpointVIncidentWeightRank,
        )?;
        aggregate.states_observed += 1;
        for action in actions.actions.iter() {
            aggregate.edges_observed += 1;
            let u_value = u
                .observation(
                    AtomicMetricKey::EndpointUIncidentWeightRank.definition().id,
                    action.edge,
                )
                .ok_or(SymmetryAuditError::Metric)?
                .value
                .clone();
            let v_value = v
                .observation(
                    AtomicMetricKey::EndpointVIncidentWeightRank.definition().id,
                    action.edge,
                )
                .ok_or(SymmetryAuditError::Metric)?
                .value
                .clone();
            if u_value != v_value {
                aggregate.asymmetric_observations += 1;
                if aggregate.first_witness.is_none() {
                    aggregate.first_witness = Some(EndpointSwapWitness {
                        problem,
                        state: state.semantic_fingerprint,
                        edge: action.edge,
                        endpoint_u_rank: u_value,
                        endpoint_v_rank: v_value,
                    });
                }
            }
        }
        state = transition_for_trace(instance, state, entry.selected_action)?;
    }
    aggregate.instances_with_asymmetry += u32::from(aggregate.asymmetric_observations != before);
    Ok(())
}

fn audit_mst_ambiguity(
    problem: StableProblemHash,
    family: TspInstanceFamily,
    instance: &TspExecutorInstance,
    selected: &DeterministicSelectedMinimumSpanningTree,
) -> Result<MstAmbiguityInstanceAudit, SymmetryAuditError> {
    let canonical = tree_edge_set(&selected.tree.edges);
    let canonical_descriptor = tree_descriptor(instance.city_count(), &canonical);
    let mut zero_edges = Vec::new();
    let mut all_exchangeable = BTreeSet::new();
    let mut all_affected = BTreeSet::new();
    let mut exchanges = Vec::new();
    let mut minimum_positive = None::<u64>;
    for &edge in &instance.canonical_edges {
        if canonical.contains(&edge) {
            continue;
        }
        let weight = instance.edge_cost(edge).ok_or(SymmetryAuditError::Mst)?;
        let maximum = *selected
            .paths
            .maximum_edge_weight
            .get(edge.left, edge.right)
            .ok_or(SymmetryAuditError::Mst)?;
        let slack = weight.checked_sub(maximum).ok_or(SymmetryAuditError::Mst)?;
        if slack == 0 {
            zero_edges.push(edge);
            let path = tree_path(instance, &canonical, edge.left, edge.right)?;
            let removable = path
                .iter()
                .copied()
                .filter(|path_edge| instance.edge_cost(*path_edge) == Some(maximum))
                .collect::<Vec<_>>();
            if removable.is_empty() {
                return Err(SymmetryAuditError::Mst);
            }
            let mut affected = BTreeSet::new();
            for path_edge in &path {
                affected.insert(path_edge.left);
                affected.insert(path_edge.right);
            }
            for removable_edge in &removable {
                all_exchangeable.insert(*removable_edge);
                let mut alternative = canonical.clone();
                alternative.remove(removable_edge);
                alternative.insert(edge);
                let descriptor = tree_descriptor(instance.city_count(), &alternative);
                exchanges.push(ZeroSlackExchangeWitness {
                    entering_edge: edge,
                    removable_edges: Box::new([*removable_edge]),
                    affected_vertices: affected
                        .iter()
                        .copied()
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    maximum_degree_before: canonical_descriptor.maximum_degree,
                    maximum_degree_after: descriptor.maximum_degree,
                    leaf_count_before: canonical_descriptor.leaf_count,
                    leaf_count_after: descriptor.leaf_count,
                    diameter_before: canonical_descriptor.diameter,
                    diameter_after: descriptor.diameter,
                });
            }
            all_affected.extend(affected);
        } else {
            minimum_positive = Some(minimum_positive.map_or(slack, |current| current.min(slack)));
        }
    }
    exchanges.sort_unstable_by_key(|witness| (witness.entering_edge, witness.removable_edges[0]));
    let uniqueness = if let Some(&edge) = zero_edges.first() {
        SelectedMstUniqueness::NonUnique {
            zero_slack_witness: edge,
        }
    } else {
        SelectedMstUniqueness::Unique {
            minimum_non_tree_replacement_slack: minimum_positive.ok_or(SymmetryAuditError::Mst)?,
        }
    };
    let divergent = maximally_divergent_mst(instance, &canonical, selected.tree.total_weight)?;
    Ok(MstAmbiguityInstanceAudit {
        problem,
        family,
        city_count: instance.matrix.city_count,
        uniqueness,
        local: LocalMstAmbiguity {
            zero_slack_non_tree_edges: zero_edges.len() as u32,
            exchangeable_tree_edges: all_exchangeable.len() as u32,
            total_exchange_witnesses: exchanges.len() as u32,
            affected_vertex_count: all_affected.len() as u32,
        },
        exchanges: exchanges.into_boxed_slice(),
        maximally_edge_divergent: divergent,
        relabelings: 0,
        exact_representative_matches: 0,
        equivalent_representative_changes: 0,
        invalid_or_weight_mismatches: 0,
        maximum_relabeling_edge_symmetric_difference: 0,
    })
}

#[derive(Clone, Copy)]
struct TreeDescriptor {
    maximum_degree: u16,
    leaf_count: u16,
    diameter: u16,
}

fn tree_edge_set(edges: &[WeightedEdge]) -> BTreeSet<CanonicalEdgeId> {
    edges
        .iter()
        .map(|edge| CanonicalEdgeId::new(edge.left, edge.right).unwrap())
        .collect()
}

fn tree_descriptor(city_count: usize, edges: &BTreeSet<CanonicalEdgeId>) -> TreeDescriptor {
    let mut adjacency = vec![Vec::new(); city_count];
    for edge in edges {
        adjacency[usize::from(edge.left)].push(usize::from(edge.right));
        adjacency[usize::from(edge.right)].push(usize::from(edge.left));
    }
    let maximum_degree = adjacency.iter().map(Vec::len).max().unwrap_or(0) as u16;
    let leaf_count = adjacency
        .iter()
        .filter(|neighbors| neighbors.len() == 1)
        .count() as u16;
    let diameter = (0..city_count)
        .flat_map(|source| tree_distances(&adjacency, source))
        .max()
        .unwrap_or(0) as u16;
    TreeDescriptor {
        maximum_degree,
        leaf_count,
        diameter,
    }
}

fn tree_distances(adjacency: &[Vec<usize>], source: usize) -> Vec<usize> {
    let mut distance = vec![usize::MAX; adjacency.len()];
    distance[source] = 0;
    let mut queue = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        for &next in &adjacency[node] {
            if distance[next] == usize::MAX {
                distance[next] = distance[node] + 1;
                queue.push_back(next);
            }
        }
    }
    distance
}

fn tree_path(
    instance: &TspExecutorInstance,
    edges: &BTreeSet<CanonicalEdgeId>,
    source: u16,
    target: u16,
) -> Result<Vec<CanonicalEdgeId>, SymmetryAuditError> {
    let mut adjacency = vec![Vec::<u16>::new(); instance.city_count()];
    for edge in edges {
        adjacency[usize::from(edge.left)].push(edge.right);
        adjacency[usize::from(edge.right)].push(edge.left);
    }
    let mut parent = vec![None; instance.city_count()];
    let mut queue = VecDeque::from([source]);
    parent[usize::from(source)] = Some(source);
    while let Some(node) = queue.pop_front() {
        if node == target {
            break;
        }
        for &next in &adjacency[usize::from(node)] {
            if parent[usize::from(next)].is_none() {
                parent[usize::from(next)] = Some(node);
                queue.push_back(next);
            }
        }
    }
    if parent[usize::from(target)].is_none() {
        return Err(SymmetryAuditError::Mst);
    }
    let mut path = Vec::new();
    let mut cursor = target;
    while cursor != source {
        let previous = parent[usize::from(cursor)].ok_or(SymmetryAuditError::Mst)?;
        path.push(CanonicalEdgeId::new(previous, cursor).unwrap());
        cursor = previous;
    }
    path.reverse();
    Ok(path)
}

fn maximally_divergent_mst(
    instance: &TspExecutorInstance,
    canonical: &BTreeSet<CanonicalEdgeId>,
    canonical_weight: u64,
) -> Result<MaximallyEdgeDivergentMstWitness, SymmetryAuditError> {
    let factor = i128::try_from(instance.city_count()).map_err(|_| SymmetryAuditError::Mst)?;
    let mut edges = instance
        .canonical_edges
        .iter()
        .map(|&edge| {
            let weight = instance.edge_cost(edge).ok_or(SymmetryAuditError::Mst)?;
            let composite = i128::from(weight)
                .checked_mul(factor)
                .and_then(|value| value.checked_add(i128::from(canonical.contains(&edge))))
                .ok_or(SymmetryAuditError::Mst)?;
            Ok((composite, edge, weight))
        })
        .collect::<Result<Vec<_>, SymmetryAuditError>>()?;
    edges.sort_unstable_by_key(|&(composite, edge, _)| (composite, edge));
    let mut dsu = DisjointSet::new(instance.city_count());
    let mut alternative = BTreeSet::new();
    let mut alternative_weight = 0_u64;
    for (_, edge, weight) in edges {
        if dsu.union(usize::from(edge.left), usize::from(edge.right)) {
            alternative.insert(edge);
            alternative_weight = alternative_weight
                .checked_add(weight)
                .ok_or(SymmetryAuditError::Mst)?;
            if alternative.len() + 1 == instance.city_count() {
                break;
            }
        }
    }
    if alternative.len() + 1 != instance.city_count() || alternative_weight != canonical_weight {
        return Err(SymmetryAuditError::Mst);
    }
    let removed = canonical
        .difference(&alternative)
        .copied()
        .collect::<Vec<_>>();
    let introduced = alternative
        .difference(canonical)
        .copied()
        .collect::<Vec<_>>();
    let shared = canonical.intersection(&alternative).count() as u16;
    let canonical_descriptor = tree_descriptor(instance.city_count(), canonical);
    let alternative_descriptor = tree_descriptor(instance.city_count(), &alternative);
    Ok(MaximallyEdgeDivergentMstWitness {
        canonical_weight,
        alternative_weight,
        shared_edges: shared,
        removed_edges: removed.into_boxed_slice(),
        introduced_edges: introduced.into_boxed_slice(),
        symmetric_difference_size: (2 * (canonical.len() - usize::from(shared))) as u16,
        maximum_degree_canonical: canonical_descriptor.maximum_degree,
        maximum_degree_alternative: alternative_descriptor.maximum_degree,
        leaf_count_canonical: canonical_descriptor.leaf_count,
        leaf_count_alternative: alternative_descriptor.leaf_count,
        diameter_canonical: canonical_descriptor.diameter,
        diameter_alternative: alternative_descriptor.diameter,
    })
}

struct DisjointSet {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl DisjointSet {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            rank: vec![0; count],
        }
    }

    fn find(&mut self, value: usize) -> usize {
        if self.parent[value] != value {
            self.parent[value] = self.find(self.parent[value]);
        }
        self.parent[value]
    }

    fn union(&mut self, left: usize, right: usize) -> bool {
        let mut left = self.find(left);
        let mut right = self.find(right);
        if left == right {
            return false;
        }
        if self.rank[left] < self.rank[right] {
            std::mem::swap(&mut left, &mut right);
        }
        self.parent[right] = left;
        if self.rank[left] == self.rank[right] {
            self.rank[left] += 1;
        }
        true
    }
}

fn symmetry_report_hash(
    report: &B35SymmetryAuditReport,
) -> Result<StableSymmetryAuditHash, SymmetryAuditError> {
    let bytes = serde_json::to_vec(report).map_err(|_| SymmetryAuditError::Serialization)?;
    let mut hash = writer("loom.lab.atomic.b35-symmetry-report-v1");
    hash.write_u64(bytes.len() as u64);
    hash.write_str(std::str::from_utf8(&bytes).map_err(|_| SymmetryAuditError::Serialization)?);
    Ok(StableSymmetryAuditHash(hash.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::StableArtifactHash;

    fn test_instance() -> TspExecutorInstance {
        let upper: Box<[u64]> = vec![3, 8, 7, 4, 6, 2].into_boxed_slice();
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            content_hash: hash_matrix(4, &upper),
            upper_triangle: upper,
        })
        .unwrap()
    }

    #[test]
    fn endpoint_orientation_is_serialization_only_and_swap_sensitive() {
        assert_eq!(
            EdgeEndpointOrientation::CanonicalSerializationOnly,
            EdgeEndpointOrientation::CanonicalSerializationOnly
        );
        let instance = test_instance();
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(&instance).unwrap();
        let representations = AvailableRepresentationBundle::default().with_selected_mst(selected);
        let trace = run_policy(
            &instance,
            &representations,
            AuditedPolicy::BestAggregatePair.decision_policy(),
            ExecutorBudget::default(),
        )
        .unwrap()
        .trace;
        let mut audit = EndpointSwapAudit::default();
        audit_endpoint_swaps(
            StableProblemHash(semantic_identity("test", "endpoint-swap")),
            &instance,
            &representations,
            &trace,
            &mut audit,
        )
        .unwrap();
        assert!(audit.asymmetric_observations > 0);
    }

    #[test]
    fn relabeled_matrix_is_an_exact_isomorphism_but_rebuilds_its_mst() {
        let instance = test_instance();
        let permutation = permutation(RelabelingKind::CyclicRotation, vec![1, 2, 3, 0]);
        let relabeled =
            TspExecutorInstance::new(permute_matrix(&instance.matrix, &permutation).unwrap())
                .unwrap();
        verify_isomorphism(&instance, &relabeled, &permutation).unwrap();
        let original = DeterministicSelectedMinimumSpanningTree::current_prim(&instance).unwrap();
        let rebuilt = DeterministicSelectedMinimumSpanningTree::current_prim(&relabeled).unwrap();
        assert_ne!(original.instance, rebuilt.instance);
    }

    #[test]
    fn mst_uniqueness_and_maximal_edge_divergence_are_exact() {
        let instance = TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([1, 1, 2, 1, 2, 1]),
            content_hash: StableArtifactHash(semantic_identity("test", "ambiguous-mst")),
        })
        .unwrap();
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(&instance).unwrap();
        let audit = audit_mst_ambiguity(
            StableProblemHash(semantic_identity("test", "ambiguous-mst-problem")),
            TspInstanceFamily::GeneralFiniteMetric,
            &instance,
            &selected,
        )
        .unwrap();
        assert!(matches!(
            audit.uniqueness,
            SelectedMstUniqueness::NonUnique { .. }
        ));
        assert!(audit.local.total_exchange_witnesses > 0);
        assert_eq!(
            audit.maximally_edge_divergent.canonical_weight,
            audit.maximally_edge_divergent.alternative_weight
        );
    }

    #[test]
    fn b35_rejects_nonstructural_profiles_before_corpus_execution() {
        assert_eq!(
            build_b35_symmetry_audit(&TspCorpusConfig::ci_smoke(), ExecutorBudget::default()),
            Err(SymmetryAuditError::Corpus)
        );
    }
}
