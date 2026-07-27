use super::{
    ActionPreorder, AdmissibleActionRanker, AdmissibleEdge, AtomicMetricKey,
    AvailableRepresentationBundle, BudgetResource, BudgetedRanking, DecisionContext,
    DecisionWorkQuote, DeterministicSelectedMinimumSpanningTree, MetricAcquisitionEngine,
    MetricDirection, MetricObservationCache, MetricRequest, MetricTerm, RankError,
    RemainingDecisionBudget, SelectionEquivalentPreorder, combine_preorders, rank_bundle,
    selection_summary,
};
use crate::loomlab::fingerprint::{
    MetricObservationBundleFingerprint, SemanticStateFingerprint, StableArtifactHash,
    StableMetricContractHash, StableMetricRegistryFingerprint, StablePolicyCacheNamespaceHash,
    StablePolicyFingerprint, StablePolicyGrammarManifestHash, StablePolicySelectionProfileHash,
    StableProblemHash, semantic_identity, writer,
};
use crate::loomlab::metrics::WorkUnits;
use serde::Serialize;
use std::cell::RefCell;

pub const SANITIZED_POLICY_GRAMMAR_VERSION: u32 = 2;
const ARTIFACT_FINGERPRINT_WORK: WorkUnits = WorkUnits(1);
const ARTIFACT_CACHE_LOOKUP_WORK: WorkUnits = WorkUnits(1);
const ARTIFACT_VALIDATION_WORK: WorkUnits = WorkUnits(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct SanitizedMetricTerm {
    pub term: MetricTerm,
    pub semantic_contract_hash: StableMetricContractHash,
}

impl SanitizedMetricTerm {
    pub fn from_term(term: MetricTerm) -> Result<Self, SanitizedPolicyError> {
        let key = term.key().ok_or(SanitizedPolicyError::UnknownMetric)?;
        if !key.is_deployable() {
            return Err(SanitizedPolicyError::ResearchOnlyMetric);
        }
        Ok(Self {
            term,
            semantic_contract_hash: metric_term_contract_hash(term),
        })
    }

    pub fn validate(self) -> Result<(), SanitizedPolicyError> {
        let rebuilt = Self::from_term(self.term)?;
        if rebuilt.semantic_contract_hash != self.semantic_contract_hash {
            return Err(SanitizedPolicyError::ContractMismatch);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum SanitizedDecisionPolicy {
    AllTied,
    Single {
        term: SanitizedMetricTerm,
    },
    Lexicographic2 {
        primary: SanitizedMetricTerm,
        secondary: SanitizedMetricTerm,
    },
}

impl SanitizedDecisionPolicy {
    pub fn validate(&self) -> Result<(), SanitizedPolicyError> {
        match self {
            Self::AllTied => Ok(()),
            Self::Single { term } => term.validate(),
            Self::Lexicographic2 { primary, secondary } => {
                primary.validate()?;
                secondary.validate()?;
                if primary.term == secondary.term {
                    return Err(SanitizedPolicyError::RepeatedTerm);
                }
                Ok(())
            }
        }
    }

    pub fn fingerprint(&self) -> Result<StablePolicyFingerprint, SanitizedPolicyError> {
        self.validate()?;
        let mut hash = writer("loom.lab.atomic.sanitized-decision-policy-v2");
        hash.write_u32(SANITIZED_POLICY_GRAMMAR_VERSION);
        match self {
            Self::AllTied => hash.write_u8(0),
            Self::Single { term } => {
                hash.write_u8(1);
                write_sanitized_term(&mut hash, *term);
            }
            Self::Lexicographic2 { primary, secondary } => {
                hash.write_u8(2);
                write_sanitized_term(&mut hash, *primary);
                write_sanitized_term(&mut hash, *secondary);
            }
        }
        Ok(StablePolicyFingerprint(hash.finish()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyEvaluationCacheMode {
    Cold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepresentationAcquisitionScope {
    Instance,
    SemanticState,
    Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct RepresentationRequirement {
    pub schema: crate::loomlab::fingerprint::StableRepresentationSchemaFingerprint,
    pub scope: RepresentationAcquisitionScope,
    pub source_fingerprint: StableArtifactHash,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AcquisitionWorkQuote {
    pub fingerprint_computation_work: WorkUnits,
    pub cache_lookup_work: WorkUnits,
    pub artifact_validation_work: WorkUnits,
    pub missing_representation_work: WorkUnits,
    pub observation_work: WorkUnits,
    pub total_work: WorkUnits,
    pub required_representations: Box<[RepresentationRequirement]>,
    pub already_published: Box<[StableArtifactHash]>,
    pub missing: Box<[crate::loomlab::fingerprint::StableRepresentationSchemaFingerprint]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SanitizedPolicyDecisionRecord {
    pub state: SemanticStateFingerprint,
    pub primary: AcquisitionWorkQuote,
    pub secondary: Option<AcquisitionWorkQuote>,
    pub primary_bundle: Option<MetricObservationBundleFingerprint>,
    pub secondary_bundle: Option<MetricObservationBundleFingerprint>,
    pub selection_preorder: SelectionEquivalentPreorder,
    pub cache_hits: u32,
    pub cache_misses: u32,
    pub published_artifacts: Box<[StableArtifactHash]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyExecutionSessionIdentity {
    pub grammar_version: u32,
    pub policy: StablePolicyFingerprint,
    pub problem: StableProblemHash,
    pub execution_run: u64,
    pub cache_namespace: StablePolicyCacheNamespaceHash,
    pub initial_cache_mode: PolicyEvaluationCacheMode,
}

struct PolicyExecutionSession {
    identity: PolicyExecutionSessionIdentity,
    engine: MetricAcquisitionEngine,
    selected_mst: Option<DeterministicSelectedMinimumSpanningTree>,
    records: Vec<SanitizedPolicyDecisionRecord>,
}

pub struct SanitizedPolicyRanker {
    policy: SanitizedDecisionPolicy,
    session: RefCell<PolicyExecutionSession>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SanitizedPolicyError {
    #[error("metric is not registered")]
    UnknownMetric,
    #[error("research-only metric cannot enter the sanitized grammar")]
    ResearchOnlyMetric,
    #[error("metric semantic contract hash does not match the registry")]
    ContractMismatch,
    #[error("lexicographic terms must be distinct")]
    RepeatedTerm,
    #[error("sanitized policy identity is invalid")]
    Identity,
}

impl SanitizedPolicyRanker {
    pub fn new(
        policy: SanitizedDecisionPolicy,
        problem: StableProblemHash,
        execution_run: u64,
    ) -> Result<Self, SanitizedPolicyError> {
        policy.validate()?;
        let policy_fingerprint = policy.fingerprint()?;
        let mut namespace = writer("loom.lab.atomic.policy-local-cache-v1");
        namespace.write_u32(SANITIZED_POLICY_GRAMMAR_VERSION);
        policy_fingerprint.0.write_canonical(&mut namespace);
        problem.0.write_canonical(&mut namespace);
        namespace.write_u64(execution_run);
        Ok(Self {
            policy,
            session: RefCell::new(PolicyExecutionSession {
                identity: PolicyExecutionSessionIdentity {
                    grammar_version: SANITIZED_POLICY_GRAMMAR_VERSION,
                    policy: policy_fingerprint,
                    problem,
                    execution_run,
                    cache_namespace: StablePolicyCacheNamespaceHash(namespace.finish()),
                    initial_cache_mode: PolicyEvaluationCacheMode::Cold,
                },
                engine: MetricAcquisitionEngine::new(MetricObservationCache::enabled()),
                selected_mst: None,
                records: Vec::new(),
            }),
        })
    }

    pub fn identity(&self) -> PolicyExecutionSessionIdentity {
        self.session.borrow().identity.clone()
    }

    pub fn take_records(&self) -> Vec<SanitizedPolicyDecisionRecord> {
        std::mem::take(&mut self.session.borrow_mut().records)
    }

    pub fn policy(&self) -> &SanitizedDecisionPolicy {
        &self.policy
    }
}

impl AdmissibleActionRanker for SanitizedPolicyRanker {
    fn quote(
        &self,
        _context: &DecisionContext<'_>,
        _actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        // All sanitized execution uses the staged override below.
        Err(RankError::Unavailable)
    }

    fn rank(
        &self,
        _context: &DecisionContext<'_>,
        _actions: &[AdmissibleEdge],
        _reservation: &mut super::DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        Err(RankError::Unavailable)
    }

    fn rank_with_budget(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        remaining: RemainingDecisionBudget,
    ) -> Result<BudgetedRanking, RankError> {
        match &self.policy {
            SanitizedDecisionPolicy::AllTied => {
                let preorder = ActionPreorder {
                    tiers: vec![actions.to_vec()],
                };
                self.session
                    .borrow_mut()
                    .records
                    .push(SanitizedPolicyDecisionRecord {
                        state: context.state.semantic_fingerprint,
                        primary: AcquisitionWorkQuote::default(),
                        secondary: None,
                        primary_bundle: None,
                        secondary_bundle: None,
                        selection_preorder: selection_summary(&preorder, &preorder),
                        cache_hits: 0,
                        cache_misses: 0,
                        published_artifacts: Box::new([]),
                    });
                Ok(BudgetedRanking::Complete {
                    preorder,
                    consumed: DecisionWorkQuote::default(),
                })
            }
            SanitizedDecisionPolicy::Single { term } => {
                self.rank_terms(context, actions, *term, None, remaining)
            }
            SanitizedDecisionPolicy::Lexicographic2 { primary, secondary } => {
                self.rank_terms(context, actions, *primary, Some(*secondary), remaining)
            }
        }
    }
}

impl SanitizedPolicyRanker {
    fn rank_terms(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        primary: SanitizedMetricTerm,
        secondary: Option<SanitizedMetricTerm>,
        remaining: RemainingDecisionBudget,
    ) -> Result<BudgetedRanking, RankError> {
        let mut session = self.session.borrow_mut();
        let mut working_mst = session.selected_mst.clone();
        let (primary_acquisition, primary_observation_quote) =
            stage_quote(context, actions.len(), primary, working_mst.as_ref())?;
        let primary_total = DecisionWorkQuote {
            admissible_action_measurements: primary_observation_quote
                .admissible_action_measurements,
            metric_work: primary_acquisition.total_work,
        };
        if let Some(exhausted) =
            budget_failure(primary_total, DecisionWorkQuote::default(), remaining)
        {
            return Ok(exhausted);
        }
        if primary_requires_mst(primary) && working_mst.is_none() {
            let built = DeterministicSelectedMinimumSpanningTree::current_prim(context.instance)
                .map_err(|_| RankError::Unavailable)?;
            if built.construction_work != primary_acquisition.missing_representation_work {
                return Err(RankError::MetricWorkContractViolation);
            }
            working_mst = Some(built);
        }
        let primary_representations = representations(working_mst.as_ref());
        let primary_context = DecisionContext {
            instance: context.instance,
            state: context.state,
            representations: &primary_representations,
        };
        let primary_request =
            MetricRequest::single(primary.term.key().ok_or(RankError::Unavailable)?);
        let primary_transaction = session
            .engine
            .begin(
                &primary_context,
                actions,
                &primary_request,
                primary_observation_quote,
            )
            .map_err(|_| RankError::MetricWorkContractViolation)?;
        let primary_preorder = rank_bundle(
            actions,
            primary_transaction.bundle(),
            primary.term.metric,
            primary.term.direction,
        )?;
        let primary_bundle =
            MetricObservationBundleFingerprint(primary_transaction.bundle().stable_fingerprint);
        let primary_hit = primary_transaction.bundle().work.cache_hit;
        let primary_top = primary_preorder
            .tiers
            .first()
            .cloned()
            .ok_or(RankError::Unavailable)?;

        let Some(secondary) = secondary.filter(|_| primary_top.len() > 1) else {
            session.engine.commit(primary_transaction);
            session.selected_mst = working_mst;
            let published = published_artifacts(session.selected_mst.as_ref());
            let cache_hits = u32::from(primary_hit)
                + u32::try_from(primary_acquisition.already_published.len()).unwrap_or(u32::MAX);
            let cache_misses = u32::from(!primary_hit)
                + u32::try_from(primary_acquisition.missing.len()).unwrap_or(u32::MAX);
            session.records.push(SanitizedPolicyDecisionRecord {
                state: context.state.semantic_fingerprint,
                primary: primary_acquisition,
                secondary: None,
                primary_bundle: Some(primary_bundle),
                secondary_bundle: None,
                selection_preorder: selection_summary(&primary_preorder, &primary_preorder),
                cache_hits,
                cache_misses,
                published_artifacts: published,
            });
            return Ok(BudgetedRanking::Complete {
                preorder: primary_preorder,
                consumed: primary_total,
            });
        };

        let (secondary_acquisition, secondary_observation_quote) =
            stage_quote(context, primary_top.len(), secondary, working_mst.as_ref())?;
        let secondary_total = DecisionWorkQuote {
            admissible_action_measurements: secondary_observation_quote
                .admissible_action_measurements,
            metric_work: secondary_acquisition.total_work,
        };
        let after_primary = RemainingDecisionBudget {
            admissible_action_measurements: remaining
                .admissible_action_measurements
                .saturating_sub(primary_total.admissible_action_measurements),
            metric_work: WorkUnits(
                remaining
                    .metric_work
                    .0
                    .saturating_sub(primary_total.metric_work.0),
            ),
        };
        if let Some(exhausted) = budget_failure(secondary_total, primary_total, after_primary) {
            drop(primary_transaction);
            return Ok(exhausted);
        }
        if primary_requires_mst(secondary) && working_mst.is_none() {
            let built = DeterministicSelectedMinimumSpanningTree::current_prim(context.instance)
                .map_err(|_| RankError::Unavailable)?;
            if built.construction_work != secondary_acquisition.missing_representation_work {
                return Err(RankError::MetricWorkContractViolation);
            }
            working_mst = Some(built);
        }
        let secondary_representations = representations(working_mst.as_ref());
        let secondary_context = DecisionContext {
            instance: context.instance,
            state: context.state,
            representations: &secondary_representations,
        };
        let secondary_request =
            MetricRequest::single(secondary.term.key().ok_or(RankError::Unavailable)?);
        let secondary_transaction = session
            .engine
            .begin(
                &secondary_context,
                &primary_top,
                &secondary_request,
                secondary_observation_quote,
            )
            .map_err(|_| RankError::MetricWorkContractViolation)?;
        let refined = rank_bundle(
            &primary_top,
            secondary_transaction.bundle(),
            secondary.term.metric,
            secondary.term.direction,
        )?;
        let secondary_bundle =
            MetricObservationBundleFingerprint(secondary_transaction.bundle().stable_fingerprint);
        let secondary_hit = secondary_transaction.bundle().work.cache_hit;
        let preorder = combine_preorders(&primary_preorder, &refined);
        session.engine.commit(primary_transaction);
        session.engine.commit(secondary_transaction);
        session.selected_mst = working_mst;
        let published = published_artifacts(session.selected_mst.as_ref());
        let cache_hits = u32::from(primary_hit)
            + u32::from(secondary_hit)
            + u32::try_from(primary_acquisition.already_published.len()).unwrap_or(u32::MAX)
            + u32::try_from(secondary_acquisition.already_published.len()).unwrap_or(u32::MAX);
        let cache_misses = u32::from(!primary_hit)
            + u32::from(!secondary_hit)
            + u32::try_from(primary_acquisition.missing.len()).unwrap_or(u32::MAX)
            + u32::try_from(secondary_acquisition.missing.len()).unwrap_or(u32::MAX);
        session.records.push(SanitizedPolicyDecisionRecord {
            state: context.state.semantic_fingerprint,
            primary: primary_acquisition,
            secondary: Some(secondary_acquisition),
            primary_bundle: Some(primary_bundle),
            secondary_bundle: Some(secondary_bundle),
            selection_preorder: selection_summary(&primary_preorder, &refined),
            cache_hits,
            cache_misses,
            published_artifacts: published,
        });
        Ok(BudgetedRanking::Complete {
            preorder,
            consumed: DecisionWorkQuote {
                admissible_action_measurements: primary_total
                    .admissible_action_measurements
                    .saturating_add(secondary_total.admissible_action_measurements),
                metric_work: WorkUnits(
                    primary_total
                        .metric_work
                        .0
                        .saturating_add(secondary_total.metric_work.0),
                ),
            },
        })
    }
}

fn stage_quote(
    context: &DecisionContext<'_>,
    action_count: usize,
    term: SanitizedMetricTerm,
    selected_mst: Option<&DeterministicSelectedMinimumSpanningTree>,
) -> Result<(AcquisitionWorkQuote, DecisionWorkQuote), RankError> {
    let request = MetricRequest::single(term.term.key().ok_or(RankError::Unavailable)?);
    let observation = MetricAcquisitionEngine::quote_uncached(context, action_count, &request)
        .map_err(|_| RankError::Unavailable)?;
    let mut quote = AcquisitionWorkQuote {
        observation_work: observation.metric_work,
        total_work: observation.metric_work,
        ..AcquisitionWorkQuote::default()
    };
    if primary_requires_mst(term) {
        let definition = term.term.key().ok_or(RankError::Unavailable)?.definition();
        quote.fingerprint_computation_work = ARTIFACT_FINGERPRINT_WORK;
        quote.cache_lookup_work = ARTIFACT_CACHE_LOOKUP_WORK;
        quote.required_representations = Box::new([RepresentationRequirement {
            schema: definition.semantic_schema,
            scope: RepresentationAcquisitionScope::Instance,
            source_fingerprint: context.instance.matrix.content_hash,
        }]);
        if let Some(mst) = selected_mst {
            quote.artifact_validation_work = ARTIFACT_VALIDATION_WORK;
            quote.already_published = Box::new([mst.provenance.artifact_fingerprint]);
        } else {
            quote.missing_representation_work = selected_mst_construction_quote(context.instance)?;
            quote.missing = Box::new([definition.semantic_schema]);
        }
        quote.total_work = WorkUnits(
            quote
                .observation_work
                .0
                .checked_add(quote.fingerprint_computation_work.0)
                .and_then(|work| work.checked_add(quote.cache_lookup_work.0))
                .and_then(|work| work.checked_add(quote.artifact_validation_work.0))
                .and_then(|work| work.checked_add(quote.missing_representation_work.0))
                .ok_or(RankError::MetricWorkContractViolation)?,
        );
    }
    Ok((quote, observation))
}

fn selected_mst_construction_quote(
    instance: &super::TspExecutorInstance,
) -> Result<WorkUnits, RankError> {
    let n =
        u64::try_from(instance.city_count()).map_err(|_| RankError::MetricWorkContractViolation)?;
    let edges = u64::try_from(instance.canonical_edges.len())
        .map_err(|_| RankError::MetricWorkContractViolation)?;
    Ok(WorkUnits(
        n.saturating_sub(1)
            .checked_add(
                n.checked_mul(n)
                    .ok_or(RankError::MetricWorkContractViolation)?,
            )
            .and_then(|work| work.checked_add(edges))
            .ok_or(RankError::MetricWorkContractViolation)?,
    ))
}

fn primary_requires_mst(term: SanitizedMetricTerm) -> bool {
    term.term
        .key()
        .is_some_and(|key| AtomicMetricKey::SELECTED_MST.contains(&key))
}

fn representations(
    selected_mst: Option<&DeterministicSelectedMinimumSpanningTree>,
) -> AvailableRepresentationBundle {
    selected_mst
        .cloned()
        .map_or_else(AvailableRepresentationBundle::default, |mst| {
            AvailableRepresentationBundle::default().with_selected_mst(mst)
        })
}

fn published_artifacts(
    selected_mst: Option<&DeterministicSelectedMinimumSpanningTree>,
) -> Box<[StableArtifactHash]> {
    match selected_mst {
        Some(mst) => vec![mst.provenance.artifact_fingerprint].into_boxed_slice(),
        None => Vec::new().into_boxed_slice(),
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PolicySelectionProfile {
    QualityFirstV1,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicySelectionProfileManifest {
    pub profile: PolicySelectionProfile,
    pub objective_order: Box<[&'static str]>,
    pub stable_hash: StablePolicySelectionProfileHash,
}

pub fn quality_first_v1_manifest() -> PolicySelectionProfileManifest {
    let objectives: Box<[&'static str]> = Box::new([
        "exact_completions_descending",
        "summed_normalized_regret_ascending",
        "maximum_regret_ascending",
        "tie_reliance_ascending",
        "average_top_tier_size_ascending",
        "deterministic_work_ascending",
        "stable_policy_fingerprint_ascending",
    ]);
    let mut hash = writer("loom.lab.atomic.policy-selection-profile-v1");
    for objective in objectives.iter() {
        hash.write_str(objective);
    }
    PolicySelectionProfileManifest {
        profile: PolicySelectionProfile::QualityFirstV1,
        objective_order: objectives,
        stable_hash: StablePolicySelectionProfileHash(hash.finish()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PolicyGrammarManifest {
    pub schema_version: u32,
    pub metric_registry_hash: StableMetricRegistryFingerprint,
    pub semantic_contract_hash: StableMetricContractHash,
    pub selection_profile: PolicySelectionProfileManifest,
    pub deployable_terms: Box<[SanitizedMetricTerm]>,
    pub policy_count: u32,
    pub manifest_hash: StablePolicyGrammarManifestHash,
}

pub fn sanitized_metric_terms() -> Box<[SanitizedMetricTerm]> {
    AtomicMetricKey::ALL
        .into_iter()
        .filter(|key| key.is_deployable())
        .flat_map(|key| {
            [MetricDirection::Minimize, MetricDirection::Maximize]
                .into_iter()
                .map(move |direction| {
                    SanitizedMetricTerm::from_term(MetricTerm::new(key, direction))
                        .expect("deployable registry term")
                })
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

pub fn sanitized_policies() -> Box<[SanitizedDecisionPolicy]> {
    let terms = sanitized_metric_terms();
    let mut policies = vec![SanitizedDecisionPolicy::AllTied];
    policies.extend(
        terms
            .iter()
            .copied()
            .map(|term| SanitizedDecisionPolicy::Single { term }),
    );
    for &primary in terms.iter() {
        for &secondary in terms.iter() {
            if primary.term != secondary.term {
                policies.push(SanitizedDecisionPolicy::Lexicographic2 { primary, secondary });
            }
        }
    }
    policies.into_boxed_slice()
}

pub fn sanitized_grammar_manifest() -> PolicyGrammarManifest {
    let terms = sanitized_metric_terms();
    let policies = sanitized_policies();
    let semantic_contract_hash = combined_contract_hash(&terms);
    let mut registry = writer("loom.lab.atomic.sanitized-metric-registry-v2");
    for term in terms.iter() {
        write_sanitized_term(&mut registry, *term);
    }
    let mut manifest = PolicyGrammarManifest {
        schema_version: SANITIZED_POLICY_GRAMMAR_VERSION,
        metric_registry_hash: StableMetricRegistryFingerprint(registry.finish()),
        semantic_contract_hash,
        selection_profile: quality_first_v1_manifest(),
        deployable_terms: terms,
        policy_count: u32::try_from(policies.len()).expect("bounded grammar count"),
        manifest_hash: StablePolicyGrammarManifestHash(semantic_identity(
            "loom.lab.atomic.sanitized-policy-grammar",
            "pending",
        )),
    };
    manifest.manifest_hash = grammar_manifest_hash(&manifest);
    manifest
}

pub fn metric_term_contract_hash(term: MetricTerm) -> StableMetricContractHash {
    let key = term.key().expect("registered metric term");
    let definition = key.definition();
    let mut hash = writer("loom.lab.atomic.metric-term-semantic-contract-v2");
    definition.id.0.write_canonical(&mut hash);
    definition.semantic_schema.0.write_canonical(&mut hash);
    hash.write_str(&format!("{:?}", definition.scope));
    hash.write_str(&format!("{:?}", definition.availability));
    hash.write_str(&format!("{:?}", definition.fidelity));
    hash.write_str(&format!("{:?}", definition.semantic_contract.symmetry));
    hash.write_str(&format!(
        "{:?}",
        definition.semantic_contract.representation_dependence
    ));
    hash.write_str(&format!("{:?}", definition.semantic_contract.deployment));
    hash.write_str(exact_codomain_name(key));
    hash.write_str(&format!("{:?}", term.direction));
    hash.write_str("exact-action-kernel-work-contract-v2");
    StableMetricContractHash(hash.finish())
}

fn exact_codomain_name(key: AtomicMetricKey) -> &'static str {
    match key {
        AtomicMetricKey::FinalCycleClosure | AtomicMetricKey::CandidateIsSelectedMstEdge => {
            "boolean"
        }
        AtomicMetricKey::EndpointDegreePairBefore => "unsigned_pair",
        AtomicMetricKey::EndpointUIncidentWeightRank
        | AtomicMetricKey::EndpointVIncidentWeightRank
        | AtomicMetricKey::CandidateEdgeWeightRank => "rank_with_tie_width",
        AtomicMetricKey::EndpointIncidentRankBest | AtomicMetricKey::EndpointIncidentRankWorst => {
            "exact_incident_rank_interval"
        }
        _ => "unsigned_integer",
    }
}

fn combined_contract_hash(terms: &[SanitizedMetricTerm]) -> StableMetricContractHash {
    let mut hash = writer("loom.lab.atomic.metric-contract-registry-v2");
    for term in terms {
        term.semantic_contract_hash.0.write_canonical(&mut hash);
    }
    StableMetricContractHash(hash.finish())
}

fn grammar_manifest_hash(manifest: &PolicyGrammarManifest) -> StablePolicyGrammarManifestHash {
    let mut hash = writer("loom.lab.atomic.sanitized-policy-grammar-manifest-v2");
    hash.write_u32(manifest.schema_version);
    manifest.metric_registry_hash.0.write_canonical(&mut hash);
    manifest.semantic_contract_hash.0.write_canonical(&mut hash);
    manifest
        .selection_profile
        .stable_hash
        .0
        .write_canonical(&mut hash);
    hash.write_u32(manifest.policy_count);
    for term in manifest.deployable_terms.iter() {
        write_sanitized_term(&mut hash, *term);
    }
    StablePolicyGrammarManifestHash(hash.finish())
}

fn write_sanitized_term(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    term: SanitizedMetricTerm,
) {
    term.term.metric.0.write_canonical(hash);
    hash.write_u8(match term.term.direction {
        MetricDirection::Minimize => 0,
        MetricDirection::Maximize => 1,
    });
    term.semantic_contract_hash.0.write_canonical(hash);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        ExecutorBudget, ExecutorConfig, ExecutorOutcome, SearchMode, execute_single_trajectory,
    };
    use crate::loomlab::fingerprint::StableArtifactHash;
    use crate::loomlab::representation::SymmetricDistanceMatrix;

    fn instance(name: &str) -> super::super::TspExecutorInstance {
        super::super::TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([1, 2, 3, 2, 3, 1]),
            content_hash: StableArtifactHash(semantic_identity("test.b3r.matrix", name)),
        })
        .unwrap()
    }

    #[test]
    fn sanitized_grammar_excludes_serialization_dependent_metrics_before_execution() {
        let manifest = sanitized_grammar_manifest();
        let n = manifest.deployable_terms.len();
        assert_eq!(manifest.policy_count as usize, 1 + n * n);
        assert!(
            manifest
                .deployable_terms
                .iter()
                .all(|term| term.validate().is_ok())
        );
        for key in [
            AtomicMetricKey::EndpointUIncidentWeightRank,
            AtomicMetricKey::EndpointVIncidentWeightRank,
        ] {
            assert_eq!(
                SanitizedMetricTerm::from_term(MetricTerm::new(key, MetricDirection::Minimize)),
                Err(SanitizedPolicyError::ResearchOnlyMetric)
            );
        }
    }

    #[test]
    fn cache_namespaces_include_policy_instance_and_run() {
        let term = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        ))
        .unwrap();
        let policy = SanitizedDecisionPolicy::Single { term };
        let a = SanitizedPolicyRanker::new(
            policy.clone(),
            StableProblemHash(instance("a").stable_fingerprint.0),
            0,
        )
        .unwrap();
        let b = SanitizedPolicyRanker::new(
            policy.clone(),
            StableProblemHash(instance("b").stable_fingerprint.0),
            0,
        )
        .unwrap();
        let c = SanitizedPolicyRanker::new(
            policy,
            StableProblemHash(instance("a").stable_fingerprint.0),
            1,
        )
        .unwrap();
        assert_ne!(a.identity().cache_namespace, b.identity().cache_namespace);
        assert_ne!(a.identity().cache_namespace, c.identity().cache_namespace);
    }

    #[test]
    fn contract_hash_tampering_fails_closed() {
        let mut term = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::EndpointIncidentRankWorst,
            MetricDirection::Minimize,
        ))
        .unwrap();
        term.semantic_contract_hash =
            StableMetricContractHash(semantic_identity("tamper", "contract"));
        assert_eq!(term.validate(), Err(SanitizedPolicyError::ContractMismatch));
    }

    #[test]
    fn stage_two_mst_miss_charges_construction_and_stage_two_hit_charges_lookup_validation() {
        let instance = instance("staged-mst");
        let problem = StableProblemHash(instance.stable_fingerprint.0);
        let final_closure = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::FinalCycleClosure,
            MetricDirection::Maximize,
        ))
        .unwrap();
        let mst_membership = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::CandidateIsSelectedMstEdge,
            MetricDirection::Maximize,
        ))
        .unwrap();
        let mst_path = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::SelectedMstPathWeight,
            MetricDirection::Minimize,
        ))
        .unwrap();
        let config = ExecutorConfig {
            mode: SearchMode::SingleTrajectory,
            budget: ExecutorBudget {
                max_metric_work: WorkUnits(1_000_000),
                ..ExecutorBudget::default()
            },
        };

        let miss = SanitizedPolicyRanker::new(
            SanitizedDecisionPolicy::Lexicographic2 {
                primary: final_closure,
                secondary: mst_path,
            },
            problem,
            0,
        )
        .unwrap();
        assert!(matches!(
            execute_single_trajectory(
                &instance,
                &AvailableRepresentationBundle::default(),
                &miss,
                config,
            ),
            ExecutorOutcome::Completed { .. }
        ));
        let miss_records = miss.take_records();
        let miss_stage = miss_records[0].secondary.as_ref().unwrap();
        assert!(miss_stage.missing_representation_work.0 > 0);
        assert_eq!(miss_stage.artifact_validation_work, WorkUnits(0));

        let hit = SanitizedPolicyRanker::new(
            SanitizedDecisionPolicy::Lexicographic2 {
                primary: mst_membership,
                secondary: mst_path,
            },
            problem,
            0,
        )
        .unwrap();
        assert!(matches!(
            execute_single_trajectory(
                &instance,
                &AvailableRepresentationBundle::default(),
                &hit,
                config,
            ),
            ExecutorOutcome::Completed { .. }
        ));
        let hit_records = hit.take_records();
        let hit_stage = hit_records[0].secondary.as_ref().unwrap();
        assert_eq!(hit_stage.missing_representation_work, WorkUnits(0));
        assert_eq!(hit_stage.cache_lookup_work, ARTIFACT_CACHE_LOOKUP_WORK);
        assert_eq!(hit_stage.artifact_validation_work, ARTIFACT_VALIDATION_WORK);
    }
}
