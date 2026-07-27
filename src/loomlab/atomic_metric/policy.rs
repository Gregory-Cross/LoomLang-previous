use super::{
    ActionPreorder, AdmissibleActionRanker, AdmissibleEdge, AtomicMetricKey, BudgetResource,
    BudgetedRanking, DecisionContext, DecisionWorkQuote, DecisionWorkReservation, ExactMetricValue,
    MetricAcquisitionEngine, MetricDefinitionId, MetricDirection, MetricObservationBundle,
    MetricObservationCache, MetricRequest, RankError, RemainingDecisionBudget,
};
use crate::loomlab::fingerprint::{
    MetricObservationBundleFingerprint, SemanticStateFingerprint, StableArtifactHash,
    StableMetricRegistryFingerprint, StablePolicyFingerprint, writer,
};
use crate::loomlab::metrics::WorkUnits;
use serde::Serialize;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct MetricTerm {
    pub metric: MetricDefinitionId,
    pub direction: MetricDirection,
}

impl MetricTerm {
    pub fn new(key: AtomicMetricKey, direction: MetricDirection) -> Self {
        Self {
            metric: key.definition().id,
            direction,
        }
    }

    pub fn key(self) -> Option<AtomicMetricKey> {
        AtomicMetricKey::ALL
            .into_iter()
            .find(|key| key.definition().id == self.metric)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum DecisionPolicy {
    AllTied,
    Single {
        term: MetricTerm,
    },
    Lexicographic2 {
        primary: MetricTerm,
        secondary: MetricTerm,
    },
}

impl DecisionPolicy {
    /// Implements `impl:LAB-ATOMIC-BOUNDED-POLICY-GRAMMAR`.
    pub fn validate(&self) -> Result<(), PolicyValidationError> {
        match self {
            Self::AllTied => Ok(()),
            Self::Single { term } => validate_term(*term),
            Self::Lexicographic2 { primary, secondary } => {
                validate_term(*primary)?;
                validate_term(*secondary)?;
                if primary == secondary {
                    return Err(PolicyValidationError::RepeatedTerm);
                }
                Ok(())
            }
        }
    }

    pub fn fingerprint(&self) -> Result<StablePolicyFingerprint, PolicyValidationError> {
        self.validate()?;
        let mut hash = writer("loom.lab.atomic.decision-policy-v1");
        match self {
            Self::AllTied => hash.write_u8(0),
            Self::Single { term } => {
                hash.write_u8(1);
                write_term(&mut hash, *term);
            }
            Self::Lexicographic2 { primary, secondary } => {
                hash.write_u8(2);
                write_term(&mut hash, *primary);
                write_term(&mut hash, *secondary);
            }
        }
        Ok(StablePolicyFingerprint(hash.finish()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RepresentationArtifactFingerprint(pub StableArtifactHash);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyAcquisitionPlan {
    pub requested_metrics: Box<[MetricDefinitionId]>,
    pub representation_dependencies: Box<[RepresentationArtifactFingerprint]>,
    pub primary_quote: DecisionWorkQuote,
    pub secondary_quote: Option<DecisionWorkQuote>,
}

impl PolicyAcquisitionPlan {
    pub fn exact_consumed(&self) -> DecisionWorkQuote {
        let secondary = self.secondary_quote.unwrap_or_default();
        DecisionWorkQuote {
            admissible_action_measurements: self
                .primary_quote
                .admissible_action_measurements
                .saturating_add(secondary.admissible_action_measurements),
            metric_work: WorkUnits(
                self.primary_quote
                    .metric_work
                    .0
                    .saturating_add(secondary.metric_work.0),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectionEquivalentPreorder {
    pub primary_tiers: Box<[Box<[super::CanonicalEdgeId]>]>,
    pub refined_primary_top: Box<[Box<[super::CanonicalEdgeId]>]>,
    pub selected_top_tier: Box<[super::CanonicalEdgeId]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyDecisionRecord {
    pub state: SemanticStateFingerprint,
    pub plan: PolicyAcquisitionPlan,
    pub primary_bundle: Option<MetricObservationBundleFingerprint>,
    pub secondary_bundle: Option<MetricObservationBundleFingerprint>,
    pub selection_preorder: SelectionEquivalentPreorder,
    pub cache_hits: u32,
    pub cache_misses: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PolicyValidationError {
    #[error("policy metric identity is not registered")]
    UnknownMetric,
    #[error("lexicographic policy repeats the same metric term")]
    RepeatedTerm,
}

pub struct ExactPolicyRanker {
    policy: DecisionPolicy,
    engine: RefCell<MetricAcquisitionEngine>,
    records: RefCell<Vec<PolicyDecisionRecord>>,
}

impl ExactPolicyRanker {
    pub fn new(policy: DecisionPolicy, cache_enabled: bool) -> Result<Self, PolicyValidationError> {
        policy.validate()?;
        Ok(Self {
            policy,
            engine: RefCell::new(MetricAcquisitionEngine::new(if cache_enabled {
                MetricObservationCache::enabled()
            } else {
                MetricObservationCache::disabled()
            })),
            records: RefCell::new(Vec::new()),
        })
    }

    pub fn take_records(&self) -> Vec<PolicyDecisionRecord> {
        std::mem::take(&mut *self.records.borrow_mut())
    }

    pub fn policy(&self) -> &DecisionPolicy {
        &self.policy
    }
}

impl AdmissibleActionRanker for ExactPolicyRanker {
    fn quote(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        match &self.policy {
            DecisionPolicy::AllTied => Ok(DecisionWorkQuote::default()),
            DecisionPolicy::Single { term }
            | DecisionPolicy::Lexicographic2 { primary: term, .. } => self
                .engine
                .borrow()
                .quote(
                    context,
                    actions,
                    &MetricRequest::single(term.key().ok_or(RankError::Unavailable)?),
                )
                .map_err(|_| RankError::Unavailable),
        }
    }

    fn rank(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        // The ordinary executor path is used by AllTied and Single. The staged
        // override below is authoritative for Lexicographic2.
        match &self.policy {
            DecisionPolicy::AllTied => {
                let preorder = ActionPreorder {
                    tiers: vec![actions.to_vec()],
                };
                self.records.borrow_mut().push(PolicyDecisionRecord {
                    state: context.state.semantic_fingerprint,
                    plan: acquisition_plan(
                        context,
                        [None, None],
                        DecisionWorkQuote::default(),
                        None,
                    ),
                    primary_bundle: None,
                    secondary_bundle: None,
                    selection_preorder: selection_summary(&preorder, &preorder),
                    cache_hits: 0,
                    cache_misses: 0,
                });
                Ok(preorder)
            }
            DecisionPolicy::Single { term } => {
                let key = term.key().ok_or(RankError::Unavailable)?;
                let request = MetricRequest::single(key);
                let quote = self
                    .engine
                    .borrow()
                    .quote(context, actions, &request)
                    .map_err(|_| RankError::Unavailable)?;
                reservation.record_action_measurements(quote.admissible_action_measurements)?;
                reservation.consume_metric_work(quote.metric_work)?;
                let transaction = self
                    .engine
                    .borrow()
                    .begin(context, actions, &request, quote)
                    .map_err(|_| RankError::Unavailable)?;
                let preorder =
                    rank_bundle(actions, transaction.bundle(), term.metric, term.direction)?;
                let primary_bundle =
                    MetricObservationBundleFingerprint(transaction.bundle().stable_fingerprint);
                let cache_hit = transaction.bundle().work.cache_hit;
                let bundle = self.engine.borrow_mut().commit(transaction);
                let summary = selection_summary(&preorder, &preorder);
                self.records.borrow_mut().push(PolicyDecisionRecord {
                    state: context.state.semantic_fingerprint,
                    plan: acquisition_plan(context, [Some(*term), None], quote, None),
                    primary_bundle: Some(primary_bundle),
                    secondary_bundle: None,
                    selection_preorder: summary,
                    cache_hits: u32::from(cache_hit),
                    cache_misses: u32::from(!cache_hit),
                });
                debug_assert_eq!(bundle.stable_fingerprint, primary_bundle.0);
                Ok(preorder)
            }
            DecisionPolicy::Lexicographic2 { .. } => Err(RankError::Unavailable),
        }
    }

    fn rank_with_budget(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        remaining: RemainingDecisionBudget,
    ) -> Result<BudgetedRanking, RankError> {
        // Implements `impl:LAB-ATOMIC-STAGED-POLICY-ACQUISITION`.
        let DecisionPolicy::Lexicographic2 { primary, secondary } = &self.policy else {
            return default_budgeted_rank(self, context, actions, remaining);
        };
        let primary_request = MetricRequest::single(primary.key().ok_or(RankError::Unavailable)?);
        let primary_quote = self
            .engine
            .borrow()
            .quote(context, actions, &primary_request)
            .map_err(|_| RankError::Unavailable)?;
        if let Some(exhausted) =
            budget_failure(primary_quote, DecisionWorkQuote::default(), remaining)
        {
            return Ok(exhausted);
        }
        let primary_transaction = self
            .engine
            .borrow()
            .begin(context, actions, &primary_request, primary_quote)
            .map_err(|_| RankError::Unavailable)?;
        let primary_preorder = rank_bundle(
            actions,
            primary_transaction.bundle(),
            primary.metric,
            primary.direction,
        )?;
        let primary_bundle =
            MetricObservationBundleFingerprint(primary_transaction.bundle().stable_fingerprint);
        let primary_hit = primary_transaction.bundle().work.cache_hit;
        let primary_top = primary_preorder
            .tiers
            .first()
            .cloned()
            .ok_or(RankError::Unavailable)?;
        if primary_top.len() == 1 {
            self.engine.borrow_mut().commit(primary_transaction);
            let summary = selection_summary(&primary_preorder, &primary_preorder);
            self.records.borrow_mut().push(PolicyDecisionRecord {
                state: context.state.semantic_fingerprint,
                plan: acquisition_plan(
                    context,
                    [Some(*primary), Some(*secondary)],
                    primary_quote,
                    None,
                ),
                primary_bundle: Some(primary_bundle),
                secondary_bundle: None,
                selection_preorder: summary,
                cache_hits: u32::from(primary_hit),
                cache_misses: u32::from(!primary_hit),
            });
            return Ok(BudgetedRanking::Complete {
                preorder: primary_preorder,
                consumed: primary_quote,
            });
        }
        let secondary_request =
            MetricRequest::single(secondary.key().ok_or(RankError::Unavailable)?);
        let secondary_quote = self
            .engine
            .borrow()
            .quote(context, &primary_top, &secondary_request)
            .map_err(|_| RankError::Unavailable)?;
        if let Some(exhausted) = budget_failure(
            secondary_quote,
            primary_quote,
            RemainingDecisionBudget {
                admissible_action_measurements: remaining
                    .admissible_action_measurements
                    .saturating_sub(primary_quote.admissible_action_measurements),
                metric_work: WorkUnits(
                    remaining
                        .metric_work
                        .0
                        .saturating_sub(primary_quote.metric_work.0),
                ),
            },
        ) {
            // Primary computation consumed work but neither transaction nor a
            // semantic decision is published.
            drop(primary_transaction);
            return Ok(exhausted);
        }
        let secondary_transaction = self
            .engine
            .borrow()
            .begin(context, &primary_top, &secondary_request, secondary_quote)
            .map_err(|_| RankError::Unavailable)?;
        let refined = rank_bundle(
            &primary_top,
            secondary_transaction.bundle(),
            secondary.metric,
            secondary.direction,
        )?;
        let secondary_bundle =
            MetricObservationBundleFingerprint(secondary_transaction.bundle().stable_fingerprint);
        let secondary_hit = secondary_transaction.bundle().work.cache_hit;
        let final_preorder = combine_preorders(&primary_preorder, &refined);
        self.engine.borrow_mut().commit(primary_transaction);
        self.engine.borrow_mut().commit(secondary_transaction);
        let plan = acquisition_plan(
            context,
            [Some(*primary), Some(*secondary)],
            primary_quote,
            Some(secondary_quote),
        );
        self.records.borrow_mut().push(PolicyDecisionRecord {
            state: context.state.semantic_fingerprint,
            plan: plan.clone(),
            primary_bundle: Some(primary_bundle),
            secondary_bundle: Some(secondary_bundle),
            selection_preorder: selection_summary(&primary_preorder, &refined),
            cache_hits: u32::from(primary_hit) + u32::from(secondary_hit),
            cache_misses: u32::from(!primary_hit) + u32::from(!secondary_hit),
        });
        Ok(BudgetedRanking::Complete {
            preorder: final_preorder,
            consumed: plan.exact_consumed(),
        })
    }
}

fn default_budgeted_rank(
    ranker: &ExactPolicyRanker,
    context: &DecisionContext<'_>,
    actions: &[AdmissibleEdge],
    remaining: RemainingDecisionBudget,
) -> Result<BudgetedRanking, RankError> {
    let quote = ranker.quote(context, actions)?;
    if let Some(exhausted) = budget_failure(quote, DecisionWorkQuote::default(), remaining) {
        return Ok(exhausted);
    }
    let mut reservation = DecisionWorkReservation::new(quote);
    let preorder = ranker.rank(context, actions, &mut reservation)?;
    reservation.finish()?;
    Ok(BudgetedRanking::Complete {
        preorder,
        consumed: quote,
    })
}

fn budget_failure(
    required: DecisionWorkQuote,
    consumed: DecisionWorkQuote,
    remaining: RemainingDecisionBudget,
) -> Option<BudgetedRanking> {
    if required.admissible_action_measurements > remaining.admissible_action_measurements {
        return Some(BudgetedRanking::Exhausted {
            resource: BudgetResource::AdmissibleActionMeasurements,
            required: WorkUnits(required.admissible_action_measurements),
            consumed,
        });
    }
    (required.metric_work.0 > remaining.metric_work.0).then_some(BudgetedRanking::Exhausted {
        resource: BudgetResource::MetricWork,
        required: required.metric_work,
        consumed,
    })
}

pub(crate) fn rank_bundle(
    actions: &[AdmissibleEdge],
    bundle: &MetricObservationBundle,
    metric: MetricDefinitionId,
    direction: MetricDirection,
) -> Result<ActionPreorder, RankError> {
    let mut ranked = actions
        .iter()
        .copied()
        .map(|action| {
            bundle
                .observation(metric, action.edge)
                .map(|observation| (observation.value.clone(), action))
                .ok_or(RankError::Unavailable)
        })
        .collect::<Result<Vec<_>, _>>()?;
    ranked.sort_unstable_by(|(left, left_action), (right, right_action)| {
        compare(left, right, direction).then_with(|| left_action.edge.cmp(&right_action.edge))
    });
    let mut tiers = Vec::<Vec<AdmissibleEdge>>::new();
    let mut previous: Option<ExactMetricValue> = None;
    for (value, action) in ranked {
        if previous.as_ref() != Some(&value) {
            tiers.push(Vec::new());
            previous = Some(value);
        }
        tiers.last_mut().expect("new policy tier").push(action);
    }
    Ok(ActionPreorder { tiers })
}

fn compare(
    left: &ExactMetricValue,
    right: &ExactMetricValue,
    direction: MetricDirection,
) -> std::cmp::Ordering {
    match direction {
        MetricDirection::Minimize => left.cmp(right),
        MetricDirection::Maximize => left.cmp(right).reverse(),
    }
}

pub(crate) fn combine_preorders(
    primary: &ActionPreorder,
    refined: &ActionPreorder,
) -> ActionPreorder {
    let mut tiers = refined.tiers.clone();
    tiers.extend(primary.tiers.iter().skip(1).cloned());
    ActionPreorder { tiers }
}

pub(crate) fn selection_summary(
    primary: &ActionPreorder,
    refined: &ActionPreorder,
) -> SelectionEquivalentPreorder {
    let canonical = |tiers: &[Vec<AdmissibleEdge>]| {
        tiers
            .iter()
            .map(|tier| {
                let mut edges = tier.iter().map(|action| action.edge).collect::<Vec<_>>();
                edges.sort_unstable();
                edges.into_boxed_slice()
            })
            .collect::<Vec<_>>()
            .into_boxed_slice()
    };
    SelectionEquivalentPreorder {
        primary_tiers: canonical(&primary.tiers),
        refined_primary_top: canonical(&refined.tiers),
        selected_top_tier: canonical(&refined.tiers)
            .first()
            .cloned()
            .unwrap_or_default(),
    }
}

fn acquisition_plan(
    context: &DecisionContext<'_>,
    terms: [Option<MetricTerm>; 2],
    primary_quote: DecisionWorkQuote,
    secondary_quote: Option<DecisionWorkQuote>,
) -> PolicyAcquisitionPlan {
    let mut metrics = terms
        .into_iter()
        .flatten()
        .map(|term| term.metric)
        .collect::<Vec<_>>();
    metrics.sort_unstable();
    metrics.dedup();
    let mut dependencies = vec![RepresentationArtifactFingerprint(
        context.instance.matrix.content_hash,
    )];
    if terms.into_iter().flatten().any(|term| {
        term.key()
            .is_some_and(|key| AtomicMetricKey::SELECTED_MST.contains(&key))
    }) {
        if let Some(mst) = &context.representations.selected_mst {
            dependencies.push(RepresentationArtifactFingerprint(
                mst.provenance.artifact_fingerprint,
            ));
        }
    }
    dependencies.sort_unstable_by_key(|dependency| dependency.0);
    dependencies.dedup();
    PolicyAcquisitionPlan {
        requested_metrics: metrics.into_boxed_slice(),
        representation_dependencies: dependencies.into_boxed_slice(),
        primary_quote,
        secondary_quote,
    }
}

fn validate_term(term: MetricTerm) -> Result<(), PolicyValidationError> {
    term.key()
        .map(|_| ())
        .ok_or(PolicyValidationError::UnknownMetric)
}

fn write_term(hash: &mut crate::loomlab::fingerprint::StableHashWriter, term: MetricTerm) {
    term.metric.0.write_canonical(hash);
    hash.write_u8(match term.direction {
        MetricDirection::Minimize => 0,
        MetricDirection::Maximize => 1,
    });
}

pub fn exact_metric_terms() -> Box<[MetricTerm]> {
    AtomicMetricKey::ALL
        .into_iter()
        .filter(|key| key.is_deployable())
        .flat_map(|key| {
            [
                MetricTerm::new(key, MetricDirection::Minimize),
                MetricTerm::new(key, MetricDirection::Maximize),
            ]
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

pub fn metric_registry_fingerprint() -> StableMetricRegistryFingerprint {
    let mut hash = writer("loom.lab.atomic.metric-registry-v1");
    for term in exact_metric_terms().iter() {
        write_term(&mut hash, *term);
    }
    StableMetricRegistryFingerprint(hash.finish())
}

pub fn all_bounded_policies() -> Box<[DecisionPolicy]> {
    let terms = exact_metric_terms();
    let mut policies = vec![DecisionPolicy::AllTied];
    policies.extend(
        terms
            .iter()
            .copied()
            .map(|term| DecisionPolicy::Single { term }),
    );
    for &primary in terms.iter() {
        for &secondary in terms.iter() {
            if primary != secondary {
                policies.push(DecisionPolicy::Lexicographic2 { primary, secondary });
            }
        }
    }
    policies.into_boxed_slice()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        AvailableRepresentationBundle, DecisionContext, DeterministicSelectedMinimumSpanningTree,
        ExecutorBudget, ExecutorConfig, ExecutorOutcome, PartialTourState, SearchMode,
        TspExecutorInstance, admissible_actions, execute_single_trajectory,
    };
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;

    fn instance() -> TspExecutorInstance {
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 5,
            upper_triangle: Box::new([1, 4, 5, 2, 2, 7, 3, 1, 4, 2]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "bounded-policy")),
        })
        .unwrap()
    }

    fn budget(metric_work: u64) -> ExecutorConfig {
        ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget: ExecutorBudget {
                max_states_expanded: 10,
                max_admissible_actions_measured: 1_000_000,
                max_metric_work: WorkUnits(metric_work),
                max_frontier_states: 1,
                wall_clock_timeout: None,
            },
        }
    }

    #[test]
    fn grammar_is_exactly_all_tied_singles_and_full_ordered_pairs() {
        let terms = exact_metric_terms();
        assert_eq!(terms.len(), 38);
        assert_eq!(all_bounded_policies().len(), 1 + 38 + 38 * 37);
        assert!(
            all_bounded_policies()
                .iter()
                .all(|policy| policy.validate().is_ok())
        );
        assert!(
            terms
                .iter()
                .all(|term| { term.key().is_some_and(AtomicMetricKey::is_deployable) })
        );
    }

    #[test]
    fn reversed_terms_share_dependencies_but_can_consume_different_work() {
        let instance = instance();
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(&instance).unwrap();
        let representations = AvailableRepresentationBundle::default().with_selected_mst(selected);
        let weight = MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        );
        let mst = MetricTerm::new(
            AtomicMetricKey::CandidateIsSelectedMstEdge,
            MetricDirection::Maximize,
        );
        let left = ExactPolicyRanker::new(
            DecisionPolicy::Lexicographic2 {
                primary: weight,
                secondary: mst,
            },
            false,
        )
        .unwrap();
        let right = ExactPolicyRanker::new(
            DecisionPolicy::Lexicographic2 {
                primary: mst,
                secondary: weight,
            },
            false,
        )
        .unwrap();
        assert!(matches!(
            execute_single_trajectory(&instance, &representations, &left, budget(1_000_000)),
            ExecutorOutcome::Completed { .. }
        ));
        assert!(matches!(
            execute_single_trajectory(&instance, &representations, &right, budget(1_000_000)),
            ExecutorOutcome::Completed { .. }
        ));
        let left_records = left.take_records();
        let right_records = right.take_records();
        assert_eq!(
            left_records[0].plan.requested_metrics,
            right_records[0].plan.requested_metrics
        );
        assert_eq!(
            left_records[0].plan.representation_dependencies,
            right_records[0].plan.representation_dependencies
        );
    }

    #[test]
    fn failed_secondary_reservation_commits_no_record_or_cache_entry() {
        let instance = instance();
        let selected = DeterministicSelectedMinimumSpanningTree::current_prim(&instance).unwrap();
        let representations = AvailableRepresentationBundle::default().with_selected_mst(selected);
        let primary = MetricTerm::new(
            AtomicMetricKey::FinalCycleClosure,
            MetricDirection::Maximize,
        );
        let secondary = MetricTerm::new(
            AtomicMetricKey::SelectedMstPathWeight,
            MetricDirection::Minimize,
        );
        let ranker =
            ExactPolicyRanker::new(DecisionPolicy::Lexicographic2 { primary, secondary }, true)
                .unwrap();
        let state = PartialTourState::initial(&instance);
        let actions = admissible_actions(&instance, &state).unwrap();
        let context = DecisionContext {
            instance: &instance,
            state: &state,
            representations: &representations,
        };
        let primary_quote = ranker
            .engine
            .borrow()
            .quote(
                &context,
                &actions.actions,
                &MetricRequest::single(primary.key().unwrap()),
            )
            .unwrap();
        let secondary_quote = ranker
            .engine
            .borrow()
            .quote(
                &context,
                &actions.actions,
                &MetricRequest::single(secondary.key().unwrap()),
            )
            .unwrap();
        let outcome = ranker
            .rank_with_budget(
                &context,
                &actions.actions,
                RemainingDecisionBudget {
                    admissible_action_measurements: primary_quote.admissible_action_measurements
                        + secondary_quote.admissible_action_measurements,
                    metric_work: WorkUnits(
                        primary_quote.metric_work.0 + secondary_quote.metric_work.0 - 1,
                    ),
                },
            )
            .unwrap();
        assert!(matches!(
            outcome,
            BudgetedRanking::Exhausted { consumed, .. } if consumed == primary_quote
        ));
        assert!(ranker.take_records().is_empty());
        assert_eq!(ranker.engine.borrow().cache_entry_count(), 0);
    }
}
