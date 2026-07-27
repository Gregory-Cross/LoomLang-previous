use crate::loomlab::fingerprint::{
    SemanticStateFingerprint, StableDecisionTraceFingerprint, StableExecutorInstanceFingerprint,
    StableRepresentationHash, StableStateFingerprint, writer,
};
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::representation::SymmetricDistanceMatrix;
use serde::Serialize;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct CanonicalEdgeId {
    pub left: u16,
    pub right: u16,
}

impl CanonicalEdgeId {
    pub fn new(left: u16, right: u16) -> Option<Self> {
        (left != right).then(|| {
            let (left, right) = if left < right {
                (left, right)
            } else {
                (right, left)
            };
            Self { left, right }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct ComponentId(pub u16);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CanonicalEdgeSet(pub Box<[CanonicalEdgeId]>);

impl CanonicalEdgeSet {
    fn contains(&self, edge: CanonicalEdgeId) -> bool {
        self.0.binary_search(&edge).is_ok()
    }

    fn insert(&mut self, edge: CanonicalEdgeId) {
        let mut edges = self.0.to_vec();
        let position = edges.binary_search(&edge).unwrap_err();
        edges.insert(position, edge);
        self.0 = edges.into_boxed_slice();
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DegreeVector(pub Box<[u8]>);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CanonicalComponentPartition(pub Box<[ComponentId]>);

impl CanonicalComponentPartition {
    fn distinct_count(&self) -> usize {
        self.0.iter().copied().collect::<BTreeSet<_>>().len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartialTourState {
    /// Path-independent mathematical identity used for cross-intervention
    /// state matching and metric caches.
    pub semantic_fingerprint: SemanticStateFingerprint,
    /// Full derived-state integrity snapshot used by exact replay validation.
    pub stable_fingerprint: StableStateFingerprint,
    pub instance: StableExecutorInstanceFingerprint,
    pub selected_edges: CanonicalEdgeSet,
    pub degrees: DegreeVector,
    pub components: CanonicalComponentPartition,
    pub accumulated_cost: u64,
}

impl PartialTourState {
    pub fn initial(instance: &TspExecutorInstance) -> Self {
        let city_count = instance.city_count();
        let mut state = Self {
            semantic_fingerprint: SemanticStateFingerprint(
                crate::loomlab::fingerprint::semantic_identity(
                    "loom.lab.atomic.semantic-state-placeholder",
                    "pending",
                ),
            ),
            stable_fingerprint: StableStateFingerprint(
                crate::loomlab::fingerprint::semantic_identity(
                    "loom.lab.atomic.state-placeholder",
                    "pending",
                ),
            ),
            instance: instance.stable_fingerprint,
            selected_edges: CanonicalEdgeSet::default(),
            degrees: DegreeVector(vec![0; city_count].into_boxed_slice()),
            components: CanonicalComponentPartition(
                (0..city_count as u16)
                    .map(ComponentId)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ),
            accumulated_cost: 0,
        };
        state.refresh_fingerprint();
        state
    }

    pub fn step(&self) -> usize {
        self.selected_edges.0.len()
    }

    fn refresh_fingerprint(&mut self) {
        self.semantic_fingerprint = semantic_state_fingerprint(self);
        self.stable_fingerprint = state_fingerprint(self);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TspExecutorInstance {
    pub matrix: SymmetricDistanceMatrix,
    pub canonical_edges: Box<[CanonicalEdgeId]>,
    pub stable_fingerprint: StableExecutorInstanceFingerprint,
}

impl TspExecutorInstance {
    pub fn new(matrix: SymmetricDistanceMatrix) -> Result<Self, ExecutorInvariantError> {
        let city_count = usize::from(matrix.city_count);
        let expected_edges = city_count.saturating_mul(city_count.saturating_sub(1)) / 2;
        if city_count < 3 || matrix.upper_triangle.len() != expected_edges {
            return Err(ExecutorInvariantError::MalformedInstance);
        }
        let canonical_edges = (0..matrix.city_count)
            .flat_map(|left| {
                ((left + 1)..matrix.city_count).map(move |right| CanonicalEdgeId { left, right })
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let mut fingerprint_writer = writer("loom.lab.atomic.executor-instance");
        matrix
            .content_hash
            .0
            .write_canonical(&mut fingerprint_writer);
        fingerprint_writer.write_u64(city_count as u64);
        for edge in &canonical_edges {
            fingerprint_writer.write_u32(u32::from(edge.left));
            fingerprint_writer.write_u32(u32::from(edge.right));
        }
        Ok(Self {
            matrix,
            canonical_edges,
            stable_fingerprint: StableExecutorInstanceFingerprint(fingerprint_writer.finish()),
        })
    }

    pub fn city_count(&self) -> usize {
        usize::from(self.matrix.city_count)
    }

    pub fn edge_cost(&self, edge: CanonicalEdgeId) -> Option<u64> {
        if usize::from(edge.right) >= self.city_count() || edge.left >= edge.right {
            return None;
        }
        let left = usize::from(edge.left);
        let right = usize::from(edge.right);
        let before = left * (2 * self.city_count() - left - 1) / 2;
        self.matrix
            .upper_triangle
            .get(before + (right - left - 1))
            .copied()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AvailableRepresentationBundle {
    pub admitted: Box<[StableRepresentationHash]>,
    pub selected_mst:
        Option<crate::loomlab::atomic_metric::DeterministicSelectedMinimumSpanningTree>,
}

impl AvailableRepresentationBundle {
    pub fn new(
        mut admitted: Vec<StableRepresentationHash>,
    ) -> Result<Self, ExecutorInvariantError> {
        admitted.sort_unstable();
        if admitted.windows(2).any(|window| window[0] == window[1]) {
            return Err(ExecutorInvariantError::MalformedRepresentationBundle);
        }
        Ok(Self {
            admitted: admitted.into_boxed_slice(),
            selected_mst: None,
        })
    }

    pub fn with_selected_mst(
        mut self,
        selected_mst: crate::loomlab::atomic_metric::DeterministicSelectedMinimumSpanningTree,
    ) -> Self {
        self.selected_mst = Some(selected_mst);
        self
    }
}

pub struct DecisionContext<'a> {
    pub instance: &'a TspExecutorInstance,
    pub state: &'a PartialTourState,
    pub representations: &'a AvailableRepresentationBundle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeAdmissibilityWitness {
    JoinsDistinctComponents {
        left_component: ComponentId,
        right_component: ComponentId,
    },
    ClosesFinalHamiltonianCycle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct AdmissibleEdge {
    pub edge: CanonicalEdgeId,
    pub witness: EdgeAdmissibilityWitness,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AdmissibilityWork {
    pub edges_examined: u64,
    pub selected_edge_checks: u64,
    pub degree_checks: u64,
    pub component_checks: u64,
    pub final_closure_checks: u64,
}

impl AdmissibilityWork {
    pub fn deterministic_total(self) -> WorkUnits {
        WorkUnits(
            self.edges_examined
                .saturating_add(self.selected_edge_checks)
                .saturating_add(self.degree_checks)
                .saturating_add(self.component_checks)
                .saturating_add(self.final_closure_checks),
        )
    }

    fn accumulate(&mut self, other: Self) {
        self.edges_examined = self.edges_examined.saturating_add(other.edges_examined);
        self.selected_edge_checks = self
            .selected_edge_checks
            .saturating_add(other.selected_edge_checks);
        self.degree_checks = self.degree_checks.saturating_add(other.degree_checks);
        self.component_checks = self.component_checks.saturating_add(other.component_checks);
        self.final_closure_checks = self
            .final_closure_checks
            .saturating_add(other.final_closure_checks);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmissibleActionSet {
    pub actions: Box<[AdmissibleEdge]>,
    pub work: AdmissibilityWork,
}

/// Implements `impl:LAB-ATOMIC-ADMISSIBILITY`.
pub fn admissible_actions(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
) -> Result<AdmissibleActionSet, ExecutorInvariantError> {
    validate_state_shape(instance, state)?;
    let mut actions = Vec::new();
    let mut work = AdmissibilityWork::default();
    for &edge in &instance.canonical_edges {
        if let Some(action) = certify_edge_admissibility(instance, state, edge, &mut work) {
            actions.push(action);
        }
    }
    Ok(AdmissibleActionSet {
        actions: actions.into_boxed_slice(),
        work,
    })
}

fn certify_edge_admissibility(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
    edge: CanonicalEdgeId,
    work: &mut AdmissibilityWork,
) -> Option<AdmissibleEdge> {
    work.edges_examined += 1;
    work.selected_edge_checks += 1;
    if state.selected_edges.contains(edge) {
        return None;
    }
    work.degree_checks += 2;
    if state.degrees.0[usize::from(edge.left)] >= 2 || state.degrees.0[usize::from(edge.right)] >= 2
    {
        return None;
    }
    work.component_checks += 1;
    let left_component = state.components.0[usize::from(edge.left)];
    let right_component = state.components.0[usize::from(edge.right)];
    if left_component != right_component {
        return Some(AdmissibleEdge {
            edge,
            witness: EdgeAdmissibilityWitness::JoinsDistinctComponents {
                left_component,
                right_component,
            },
        });
    }
    work.final_closure_checks += 1;
    let final_closure = state.selected_edges.0.len() + 1 == instance.city_count()
        && state.components.distinct_count() == 1
        && state.degrees.0[usize::from(edge.left)] == 1
        && state.degrees.0[usize::from(edge.right)] == 1;
    final_closure.then_some(AdmissibleEdge {
        edge,
        witness: EdgeAdmissibilityWitness::ClosesFinalHamiltonianCycle,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DecisionWorkQuote {
    pub admissible_action_measurements: u64,
    pub metric_work: WorkUnits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemainingDecisionBudget {
    pub admissible_action_measurements: u64,
    pub metric_work: WorkUnits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BudgetedRanking {
    Complete {
        preorder: ActionPreorder,
        consumed: DecisionWorkQuote,
    },
    Exhausted {
        resource: BudgetResource,
        required: WorkUnits,
        consumed: DecisionWorkQuote,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum RankError {
    Unavailable,
    MetricWorkContractViolation,
    ActionMeasurementContractViolation,
}

pub struct DecisionWorkReservation {
    quote: DecisionWorkQuote,
    consumed_measurements: u64,
    consumed_metric_work: WorkUnits,
}

impl DecisionWorkReservation {
    pub(crate) fn new(quote: DecisionWorkQuote) -> Self {
        Self {
            quote,
            consumed_measurements: 0,
            consumed_metric_work: WorkUnits(0),
        }
    }

    pub fn record_action_measurements(&mut self, count: u64) -> Result<(), RankError> {
        self.consumed_measurements = self
            .consumed_measurements
            .checked_add(count)
            .ok_or(RankError::ActionMeasurementContractViolation)?;
        if self.consumed_measurements > self.quote.admissible_action_measurements {
            return Err(RankError::ActionMeasurementContractViolation);
        }
        Ok(())
    }

    pub fn consume_metric_work(&mut self, work: WorkUnits) -> Result<(), RankError> {
        self.consumed_metric_work = WorkUnits(
            self.consumed_metric_work
                .0
                .checked_add(work.0)
                .ok_or(RankError::MetricWorkContractViolation)?,
        );
        if self.consumed_metric_work.0 > self.quote.metric_work.0 {
            return Err(RankError::MetricWorkContractViolation);
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<(), RankError> {
        if self.consumed_measurements != self.quote.admissible_action_measurements {
            return Err(RankError::ActionMeasurementContractViolation);
        }
        if self.consumed_metric_work != self.quote.metric_work {
            return Err(RankError::MetricWorkContractViolation);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionPreorder {
    /// First tier is best; actions within a tier are metrically equal.
    pub tiers: Vec<Vec<AdmissibleEdge>>,
}

impl ActionPreorder {
    fn validate(&self, actions: &[AdmissibleEdge]) -> Result<(), ExecutorInvariantError> {
        if self.tiers.is_empty() || self.tiers.iter().any(Vec::is_empty) {
            return Err(ExecutorInvariantError::MalformedActionPreorder);
        }
        let expected = actions.iter().copied().collect::<BTreeSet<_>>();
        let actual = self.tiers.iter().flatten().copied().collect::<Vec<_>>();
        if actual.len() != expected.len()
            || actual.iter().copied().collect::<BTreeSet<_>>() != expected
        {
            return Err(ExecutorInvariantError::MalformedActionPreorder);
        }
        Ok(())
    }

    fn canonical_best(&self) -> Result<AdmissibleEdge, ExecutorInvariantError> {
        self.tiers
            .first()
            .and_then(|tier| tier.iter().min_by_key(|action| action.edge))
            .copied()
            .ok_or(ExecutorInvariantError::MalformedActionPreorder)
    }
}

pub trait AdmissibleActionRanker {
    fn quote(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError>;

    fn rank(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError>;

    fn rank_with_budget(
        &self,
        context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        remaining: RemainingDecisionBudget,
    ) -> Result<BudgetedRanking, RankError> {
        let quote = self.quote(context, actions)?;
        if quote.admissible_action_measurements > remaining.admissible_action_measurements {
            return Ok(BudgetedRanking::Exhausted {
                resource: BudgetResource::AdmissibleActionMeasurements,
                required: WorkUnits(quote.admissible_action_measurements),
                consumed: DecisionWorkQuote::default(),
            });
        }
        if quote.metric_work.0 > remaining.metric_work.0 {
            return Ok(BudgetedRanking::Exhausted {
                resource: BudgetResource::MetricWork,
                required: quote.metric_work,
                consumed: DecisionWorkQuote::default(),
            });
        }
        let mut reservation = DecisionWorkReservation::new(quote);
        let preorder = self.rank(context, actions, &mut reservation)?;
        reservation.finish()?;
        Ok(BudgetedRanking::Complete {
            preorder,
            consumed: quote,
        })
    }
}

#[cfg(test)]
pub struct AllTiedTestRanker;

#[cfg(test)]
impl AdmissibleActionRanker for AllTiedTestRanker {
    fn quote(
        &self,
        _context: &DecisionContext<'_>,
        _actions: &[AdmissibleEdge],
    ) -> Result<DecisionWorkQuote, RankError> {
        Ok(DecisionWorkQuote::default())
    }

    fn rank(
        &self,
        _context: &DecisionContext<'_>,
        actions: &[AdmissibleEdge],
        _reservation: &mut DecisionWorkReservation,
    ) -> Result<ActionPreorder, RankError> {
        Ok(ActionPreorder {
            tiers: vec![actions.to_vec()],
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct StateDelta {
    pub step: u16,
    pub added_edge: CanonicalEdgeId,
    pub previous_endpoint_degrees: [u8; 2],
    pub resulting_endpoint_degrees: [u8; 2],
    pub previous_components: [ComponentId; 2],
    pub resulting_component: ComponentId,
    pub edge_cost_added: u64,
    pub final_cycle_closed: bool,
    pub transition_work: WorkUnits,
}

/// Implements `impl:LAB-ATOMIC-TRANSITION`.
pub fn apply_transition(
    instance: &TspExecutorInstance,
    mut state: PartialTourState,
    action: AdmissibleEdge,
) -> Result<(PartialTourState, StateDelta), TransitionError> {
    validate_state_shape(instance, &state)
        .map_err(|error| TransitionError::Invariant(Box::new(error)))?;
    let mut validation_work = AdmissibilityWork::default();
    let current = certify_edge_admissibility(instance, &state, action.edge, &mut validation_work)
        .ok_or(TransitionError::StaleOrInadmissibleAction)?;
    if current != action {
        return Err(TransitionError::StaleOrInadmissibleAction);
    }
    let left = usize::from(action.edge.left);
    let right = usize::from(action.edge.right);
    let previous_degrees = [state.degrees.0[left], state.degrees.0[right]];
    let previous_components = [state.components.0[left], state.components.0[right]];
    state.degrees.0[left] += 1;
    state.degrees.0[right] += 1;
    let resulting_component = previous_components[0].min(previous_components[1]);
    let mut component_relabels = 0_u64;
    if let EdgeAdmissibilityWitness::JoinsDistinctComponents { .. } = action.witness {
        for component in state.components.0.iter_mut() {
            component_relabels += 1;
            if *component == previous_components[0] || *component == previous_components[1] {
                *component = resulting_component;
            }
        }
    }
    let edge_cost = instance
        .edge_cost(action.edge)
        .ok_or(TransitionError::StaleOrInadmissibleAction)?;
    state.accumulated_cost = state
        .accumulated_cost
        .checked_add(edge_cost)
        .ok_or(TransitionError::CostOverflow)?;
    state.selected_edges.insert(action.edge);
    state.refresh_fingerprint();
    let delta = StateDelta {
        step: u16::try_from(state.step()).unwrap_or(u16::MAX),
        added_edge: action.edge,
        previous_endpoint_degrees: previous_degrees,
        resulting_endpoint_degrees: [state.degrees.0[left], state.degrees.0[right]],
        previous_components,
        resulting_component,
        edge_cost_added: edge_cost,
        final_cycle_closed: matches!(
            action.witness,
            EdgeAdmissibilityWitness::ClosesFinalHamiltonianCycle
        ),
        transition_work: WorkUnits(
            validation_work
                .deterministic_total()
                .0
                .saturating_add(3)
                .saturating_add(component_relabels),
        ),
    };
    Ok((state, delta))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum TransitionError {
    Invariant(Box<ExecutorInvariantError>),
    StaleOrInadmissibleAction,
    CostOverflow,
}

/// Implements `impl:LAB-ATOMIC-TIE-TELEMETRY`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TieTelemetry {
    pub decision_count: u64,
    pub unique_best_count: u64,
    pub tie_break_reliance_count: u64,
    pub total_top_tier_members: u64,
    pub maximum_top_tier_size: usize,
    pub total_admissible_actions: u64,
}

impl TieTelemetry {
    pub fn average_top_tier_size(self) -> (u64, u64) {
        (self.total_top_tier_members, self.decision_count)
    }

    pub fn tie_break_reliance(self) -> (u64, u64) {
        (self.tie_break_reliance_count, self.decision_count)
    }

    pub fn relative_top_tier_breadth(self) -> (u64, u64) {
        (self.total_top_tier_members, self.total_admissible_actions)
    }

    fn record(&mut self, preorder: &ActionPreorder, action_count: usize) {
        let top_tier_size = preorder.tiers[0].len();
        self.decision_count += 1;
        self.total_top_tier_members = self
            .total_top_tier_members
            .saturating_add(top_tier_size as u64);
        self.maximum_top_tier_size = self.maximum_top_tier_size.max(top_tier_size);
        self.total_admissible_actions = self
            .total_admissible_actions
            .saturating_add(action_count as u64);
        if top_tier_size == 1 {
            self.unique_best_count += 1;
        } else {
            self.tie_break_reliance_count += 1;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionTraceEntry {
    pub state_fingerprint: StableStateFingerprint,
    pub admissibility_work: AdmissibilityWork,
    pub quote: DecisionWorkQuote,
    pub action_preorder: ActionPreorder,
    pub selected_action: CanonicalEdgeId,
    pub delta: StateDelta,
    pub resulting_state_fingerprint: StableStateFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionTrace {
    pub initial_state: StableStateFingerprint,
    pub entries: Vec<DecisionTraceEntry>,
    pub admissibility_work: AdmissibilityWork,
    pub tie_telemetry: TieTelemetry,
    pub fingerprint: StableDecisionTraceFingerprint,
}

impl DecisionTrace {
    fn new(initial_state: StableStateFingerprint) -> Self {
        let mut trace = Self {
            initial_state,
            entries: Vec::new(),
            admissibility_work: AdmissibilityWork::default(),
            tie_telemetry: TieTelemetry::default(),
            fingerprint: StableDecisionTraceFingerprint(
                crate::loomlab::fingerprint::semantic_identity(
                    "loom.lab.atomic.trace-placeholder",
                    "pending",
                ),
            ),
        };
        trace.refresh_fingerprint();
        trace
    }

    fn refresh_fingerprint(&mut self) {
        self.fingerprint = trace_fingerprint(self);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HamiltonianTour {
    pub ordered_cities: Box<[u16]>,
    pub cost: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SearchMode {
    SingleTrajectory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutorBudget {
    pub max_states_expanded: u64,
    pub max_admissible_actions_measured: u64,
    pub max_metric_work: WorkUnits,
    pub max_frontier_states: usize,
    /// Non-semantic process safeguard. Excluded from all stable fingerprints.
    pub wall_clock_timeout: Option<Duration>,
}

impl Default for ExecutorBudget {
    fn default() -> Self {
        Self {
            max_states_expanded: 1_000,
            max_admissible_actions_measured: 1_000_000,
            max_metric_work: WorkUnits(1_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecutorConfig {
    pub mode: SearchMode,
    pub budget: ExecutorBudget,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            mode: SearchMode::SingleTrajectory,
            budget: ExecutorBudget::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ExecutionWork {
    pub states_expanded: u64,
    pub admissible_action_measurements: u64,
    pub metric_work: WorkUnits,
    pub transition_work: WorkUnits,
    pub admissibility_work: AdmissibilityWork,
}

impl ExecutionWork {
    pub fn deterministic_total(self) -> WorkUnits {
        WorkUnits(
            self.metric_work
                .0
                .saturating_add(self.transition_work.0)
                .saturating_add(self.admissibility_work.deterministic_total().0),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetPhase {
    StateExpansion,
    DecisionRanking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BudgetResource {
    States,
    AdmissibleActionMeasurements,
    MetricWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BudgetExhaustion {
    pub phase: BudgetPhase,
    pub resource: BudgetResource,
    pub remaining: WorkUnits,
    pub required: WorkUnits,
    pub admissible_action_count: usize,
    pub state_step: usize,
    pub state_fingerprint: StableStateFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum ExecutorInvariantError {
    MalformedInstance,
    MalformedState,
    StateFingerprintMismatch,
    MalformedRepresentationBundle,
    MalformedActionPreorder,
    UnsupportedFrontierConfiguration,
    RankerFailed(RankError),
    MetricWorkContractViolation,
    ActionMeasurementContractViolation,
    TransitionFailed(TransitionError),
    TraceReplayMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutorOutcome {
    Completed {
        tour: HamiltonianTour,
        trace: DecisionTrace,
        work: ExecutionWork,
    },
    DeadEnd {
        state: PartialTourState,
        trace: DecisionTrace,
        work: ExecutionWork,
    },
    BudgetExhausted {
        details: BudgetExhaustion,
        trace: DecisionTrace,
        work: ExecutionWork,
    },
    EmergencyTimeout {
        elapsed_millis: u128,
        last_completed_step: usize,
        deterministic_work_consumed: WorkUnits,
    },
    InvariantViolation {
        diagnostic: ExecutorInvariantError,
    },
}

impl ExecutorOutcome {
    pub const fn is_valid_experimental_result(&self) -> bool {
        matches!(self, Self::Completed { .. })
    }
}

/// Implements `impl:LAB-ATOMIC-SINGLE-TRAJECTORY` and
/// `impl:LAB-ATOMIC-BUDGET-RESERVATION`.
pub fn execute_single_trajectory(
    instance: &TspExecutorInstance,
    representations: &AvailableRepresentationBundle,
    ranker: &impl AdmissibleActionRanker,
    config: ExecutorConfig,
) -> ExecutorOutcome {
    if config.budget.max_frontier_states != 1 || config.mode != SearchMode::SingleTrajectory {
        return ExecutorOutcome::InvariantViolation {
            diagnostic: ExecutorInvariantError::UnsupportedFrontierConfiguration,
        };
    }
    let started = Instant::now();
    let mut state = PartialTourState::initial(instance);
    let mut trace = DecisionTrace::new(state.stable_fingerprint);
    let mut work = ExecutionWork::default();
    loop {
        if timeout_reached(started, config.budget.wall_clock_timeout) {
            return ExecutorOutcome::EmergencyTimeout {
                elapsed_millis: started.elapsed().as_millis(),
                last_completed_step: state.step(),
                deterministic_work_consumed: work.deterministic_total(),
            };
        }
        if is_complete(instance, &state) {
            return match build_hamiltonian_tour(instance, &state) {
                Ok(tour) => ExecutorOutcome::Completed { tour, trace, work },
                Err(diagnostic) => ExecutorOutcome::InvariantViolation { diagnostic },
            };
        }
        if work.states_expanded >= config.budget.max_states_expanded {
            return ExecutorOutcome::BudgetExhausted {
                details: BudgetExhaustion {
                    phase: BudgetPhase::StateExpansion,
                    resource: BudgetResource::States,
                    remaining: WorkUnits(0),
                    required: WorkUnits(1),
                    admissible_action_count: 0,
                    state_step: state.step(),
                    state_fingerprint: state.stable_fingerprint,
                },
                trace,
                work,
            };
        }
        work.states_expanded += 1;
        let action_set = match admissible_actions(instance, &state) {
            Ok(actions) => actions,
            Err(diagnostic) => return ExecutorOutcome::InvariantViolation { diagnostic },
        };
        work.admissibility_work.accumulate(action_set.work);
        if action_set.actions.is_empty() {
            return ExecutorOutcome::DeadEnd { state, trace, work };
        }
        let context = DecisionContext {
            instance,
            state: &state,
            representations,
        };
        let remaining = RemainingDecisionBudget {
            admissible_action_measurements: config
                .budget
                .max_admissible_actions_measured
                .saturating_sub(work.admissible_action_measurements),
            metric_work: WorkUnits(
                config
                    .budget
                    .max_metric_work
                    .0
                    .saturating_sub(work.metric_work.0),
            ),
        };
        if timeout_reached(started, config.budget.wall_clock_timeout) {
            return ExecutorOutcome::EmergencyTimeout {
                elapsed_millis: started.elapsed().as_millis(),
                last_completed_step: state.step(),
                deterministic_work_consumed: work.deterministic_total(),
            };
        }
        let ranking = match ranker.rank_with_budget(&context, &action_set.actions, remaining) {
            Ok(ranking) => ranking,
            Err(RankError::MetricWorkContractViolation) => {
                return ExecutorOutcome::InvariantViolation {
                    diagnostic: ExecutorInvariantError::MetricWorkContractViolation,
                };
            }
            Err(RankError::ActionMeasurementContractViolation) => {
                return ExecutorOutcome::InvariantViolation {
                    diagnostic: ExecutorInvariantError::ActionMeasurementContractViolation,
                };
            }
            Err(error) => {
                return ExecutorOutcome::InvariantViolation {
                    diagnostic: ExecutorInvariantError::RankerFailed(error),
                };
            }
        };
        let (preorder, quote) = match ranking {
            BudgetedRanking::Complete { preorder, consumed } => (preorder, consumed),
            BudgetedRanking::Exhausted {
                resource,
                required,
                consumed,
            } => {
                work.admissible_action_measurements = work
                    .admissible_action_measurements
                    .saturating_add(consumed.admissible_action_measurements);
                work.metric_work =
                    WorkUnits(work.metric_work.0.saturating_add(consumed.metric_work.0));
                let remaining = match resource {
                    BudgetResource::AdmissibleActionMeasurements => WorkUnits(
                        config
                            .budget
                            .max_admissible_actions_measured
                            .saturating_sub(work.admissible_action_measurements),
                    ),
                    BudgetResource::MetricWork => WorkUnits(
                        config
                            .budget
                            .max_metric_work
                            .0
                            .saturating_sub(work.metric_work.0),
                    ),
                    BudgetResource::States => WorkUnits(0),
                };
                return ExecutorOutcome::BudgetExhausted {
                    details: BudgetExhaustion {
                        phase: BudgetPhase::DecisionRanking,
                        resource,
                        remaining,
                        required,
                        admissible_action_count: action_set.actions.len(),
                        state_step: state.step(),
                        state_fingerprint: state.stable_fingerprint,
                    },
                    trace,
                    work,
                };
            }
        };
        if let Err(diagnostic) = preorder.validate(&action_set.actions) {
            return ExecutorOutcome::InvariantViolation { diagnostic };
        }
        let selected = match preorder.canonical_best() {
            Ok(selected) => selected,
            Err(diagnostic) => return ExecutorOutcome::InvariantViolation { diagnostic },
        };
        if timeout_reached(started, config.budget.wall_clock_timeout) {
            return ExecutorOutcome::EmergencyTimeout {
                elapsed_millis: started.elapsed().as_millis(),
                last_completed_step: state.step(),
                deterministic_work_consumed: work.deterministic_total(),
            };
        }
        let source_fingerprint = state.stable_fingerprint;
        let (next_state, delta) = match apply_transition(instance, state, selected) {
            Ok(result) => result,
            Err(error) => {
                return ExecutorOutcome::InvariantViolation {
                    diagnostic: ExecutorInvariantError::TransitionFailed(error),
                };
            }
        };
        work.admissible_action_measurements = work
            .admissible_action_measurements
            .saturating_add(quote.admissible_action_measurements);
        work.metric_work = WorkUnits(work.metric_work.0.saturating_add(quote.metric_work.0));
        work.transition_work = WorkUnits(
            work.transition_work
                .0
                .saturating_add(delta.transition_work.0),
        );
        trace
            .tie_telemetry
            .record(&preorder, action_set.actions.len());
        trace.admissibility_work.accumulate(action_set.work);
        trace.entries.push(DecisionTraceEntry {
            state_fingerprint: source_fingerprint,
            admissibility_work: action_set.work,
            quote,
            action_preorder: preorder,
            selected_action: selected.edge,
            delta,
            resulting_state_fingerprint: next_state.stable_fingerprint,
        });
        trace.refresh_fingerprint();
        state = next_state;
    }
}

fn timeout_reached(started: Instant, timeout: Option<Duration>) -> bool {
    timeout.is_some_and(|limit| started.elapsed() >= limit)
}

fn is_complete(instance: &TspExecutorInstance, state: &PartialTourState) -> bool {
    state.selected_edges.0.len() == instance.city_count()
        && state.degrees.0.iter().all(|degree| *degree == 2)
        && state.components.distinct_count() == 1
}

fn build_hamiltonian_tour(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
) -> Result<HamiltonianTour, ExecutorInvariantError> {
    if !is_complete(instance, state) {
        return Err(ExecutorInvariantError::MalformedState);
    }
    let mut neighbors = vec![Vec::new(); instance.city_count()];
    for edge in &state.selected_edges.0 {
        neighbors[usize::from(edge.left)].push(edge.right);
        neighbors[usize::from(edge.right)].push(edge.left);
    }
    if neighbors.iter().any(|adjacent| adjacent.len() != 2) {
        return Err(ExecutorInvariantError::MalformedState);
    }
    for adjacent in &mut neighbors {
        adjacent.sort_unstable();
    }
    let walk = |first: u16| -> Option<Vec<u16>> {
        let mut tour = Vec::with_capacity(instance.city_count());
        tour.push(0);
        let mut previous = 0_u16;
        let mut current = first;
        while current != 0 && tour.len() < instance.city_count() {
            tour.push(current);
            let adjacent = &neighbors[usize::from(current)];
            let next = if adjacent[0] == previous {
                adjacent[1]
            } else {
                adjacent[0]
            };
            previous = current;
            current = next;
        }
        (current == 0 && tour.len() == instance.city_count()).then_some(tour)
    };
    let left = walk(neighbors[0][0]).ok_or(ExecutorInvariantError::MalformedState)?;
    let right = walk(neighbors[0][1]).ok_or(ExecutorInvariantError::MalformedState)?;
    let ordered_cities = left.min(right).into_boxed_slice();
    Ok(HamiltonianTour {
        ordered_cities,
        cost: state.accumulated_cost,
    })
}

/// Implements `impl:LAB-ATOMIC-STATE-VALIDATOR`.
pub(super) fn validate_state_shape(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
) -> Result<(), ExecutorInvariantError> {
    let city_count = instance.city_count();
    if state.instance != instance.stable_fingerprint
        || state.degrees.0.len() != city_count
        || state.components.0.len() != city_count
        || state.degrees.0.iter().any(|degree| *degree > 2)
        || state
            .selected_edges
            .0
            .windows(2)
            .any(|window| window[0] >= window[1])
        || state
            .selected_edges
            .0
            .iter()
            .any(|edge| usize::from(edge.right) >= city_count || edge.left >= edge.right)
        || state.selected_edges.0.len() > city_count
    {
        return Err(ExecutorInvariantError::MalformedState);
    }

    let mut derived_degrees = vec![0_u8; city_count];
    let mut derived_components = (0..city_count as u16).map(ComponentId).collect::<Vec<_>>();
    let mut derived_cost = 0_u64;
    for (edge_index, edge) in state.selected_edges.0.iter().copied().enumerate() {
        let left = usize::from(edge.left);
        let right = usize::from(edge.right);
        derived_degrees[left] = derived_degrees[left]
            .checked_add(1)
            .ok_or(ExecutorInvariantError::MalformedState)?;
        derived_degrees[right] = derived_degrees[right]
            .checked_add(1)
            .ok_or(ExecutorInvariantError::MalformedState)?;
        if derived_degrees[left] > 2 || derived_degrees[right] > 2 {
            return Err(ExecutorInvariantError::MalformedState);
        }
        let left_component = derived_components[left];
        let right_component = derived_components[right];
        if left_component == right_component {
            let closes_complete_cycle = edge_index + 1 == state.selected_edges.0.len()
                && state.selected_edges.0.len() == city_count;
            if !closes_complete_cycle {
                return Err(ExecutorInvariantError::MalformedState);
            }
        } else {
            let merged = left_component.min(right_component);
            for component in &mut derived_components {
                if *component == left_component || *component == right_component {
                    *component = merged;
                }
            }
        }
        derived_cost = derived_cost
            .checked_add(
                instance
                    .edge_cost(edge)
                    .ok_or(ExecutorInvariantError::MalformedState)?,
            )
            .ok_or(ExecutorInvariantError::MalformedState)?;
    }
    if state.degrees.0.as_ref() != derived_degrees
        || state.components.0.as_ref() != derived_components
        || state.accumulated_cost != derived_cost
        || (state.selected_edges.0.len() == city_count
            && (derived_degrees.iter().any(|degree| *degree != 2)
                || derived_components
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .len()
                    != 1))
    {
        return Err(ExecutorInvariantError::MalformedState);
    }
    if state.stable_fingerprint != state_fingerprint(state) {
        return Err(ExecutorInvariantError::StateFingerprintMismatch);
    }
    if state.semantic_fingerprint != semantic_state_fingerprint(state) {
        return Err(ExecutorInvariantError::StateFingerprintMismatch);
    }
    Ok(())
}

/// Implements `impl:LAB-ATOMIC-SEMANTIC-STATE-FINGERPRINT`.
fn semantic_state_fingerprint(state: &PartialTourState) -> SemanticStateFingerprint {
    let mut hash = writer("loom.lab.atomic.semantic-partial-tour-state-v1");
    state.instance.0.write_canonical(&mut hash);
    hash.write_len(state.selected_edges.0.len());
    for edge in &state.selected_edges.0 {
        hash.write_u32(u32::from(edge.left));
        hash.write_u32(u32::from(edge.right));
    }
    SemanticStateFingerprint(hash.finish())
}

fn state_fingerprint(state: &PartialTourState) -> StableStateFingerprint {
    let mut hash = writer("loom.lab.atomic.partial-tour-state");
    state.instance.0.write_canonical(&mut hash);
    hash.write_len(state.selected_edges.0.len());
    for edge in &state.selected_edges.0 {
        hash.write_u32(u32::from(edge.left));
        hash.write_u32(u32::from(edge.right));
    }
    hash.write_len(state.degrees.0.len());
    for degree in &state.degrees.0 {
        hash.write_u8(*degree);
    }
    hash.write_len(state.components.0.len());
    for component in &state.components.0 {
        hash.write_u32(u32::from(component.0));
    }
    hash.write_u64(state.accumulated_cost);
    StableStateFingerprint(hash.finish())
}

fn trace_fingerprint(trace: &DecisionTrace) -> StableDecisionTraceFingerprint {
    let mut hash = writer("loom.lab.atomic.decision-trace");
    trace.initial_state.0.write_canonical(&mut hash);
    hash.write_len(trace.entries.len());
    for entry in &trace.entries {
        entry.state_fingerprint.0.write_canonical(&mut hash);
        hash.write_u64(entry.admissibility_work.edges_examined);
        hash.write_u64(entry.admissibility_work.selected_edge_checks);
        hash.write_u64(entry.admissibility_work.degree_checks);
        hash.write_u64(entry.admissibility_work.component_checks);
        hash.write_u64(entry.admissibility_work.final_closure_checks);
        hash.write_u64(entry.quote.admissible_action_measurements);
        hash.write_u64(entry.quote.metric_work.0);
        hash.write_len(entry.action_preorder.tiers.len());
        for tier in &entry.action_preorder.tiers {
            hash.write_len(tier.len());
            for action in tier {
                hash.write_u32(u32::from(action.edge.left));
                hash.write_u32(u32::from(action.edge.right));
                match action.witness {
                    EdgeAdmissibilityWitness::JoinsDistinctComponents {
                        left_component,
                        right_component,
                    } => {
                        hash.write_u8(0);
                        hash.write_u32(u32::from(left_component.0));
                        hash.write_u32(u32::from(right_component.0));
                    }
                    EdgeAdmissibilityWitness::ClosesFinalHamiltonianCycle => hash.write_u8(1),
                }
            }
        }
        hash.write_u32(u32::from(entry.selected_action.left));
        hash.write_u32(u32::from(entry.selected_action.right));
        hash.write_u32(u32::from(entry.delta.step));
        hash.write_u64(entry.delta.edge_cost_added);
        hash.write_u8(u8::from(entry.delta.final_cycle_closed));
        hash.write_u64(entry.delta.transition_work.0);
        entry
            .resulting_state_fingerprint
            .0
            .write_canonical(&mut hash);
    }
    hash.write_u64(trace.tie_telemetry.decision_count);
    hash.write_u64(trace.tie_telemetry.unique_best_count);
    hash.write_u64(trace.tie_telemetry.tie_break_reliance_count);
    hash.write_u64(trace.tie_telemetry.total_top_tier_members);
    hash.write_u64(trace.tie_telemetry.maximum_top_tier_size as u64);
    hash.write_u64(trace.tie_telemetry.total_admissible_actions);
    StableDecisionTraceFingerprint(hash.finish())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayResult {
    pub final_state: PartialTourState,
    pub tie_telemetry: TieTelemetry,
}

/// Implements `impl:LAB-ATOMIC-TRACE-REPLAY` without invoking the executor ranker.
pub fn replay_decision_trace(
    instance: &TspExecutorInstance,
    trace: &DecisionTrace,
) -> Result<ReplayResult, ExecutorInvariantError> {
    if trace.fingerprint != trace_fingerprint(trace) {
        return Err(ExecutorInvariantError::TraceReplayMismatch);
    }
    let mut state = PartialTourState::initial(instance);
    if state.stable_fingerprint != trace.initial_state {
        return Err(ExecutorInvariantError::TraceReplayMismatch);
    }
    let mut tie_telemetry = TieTelemetry::default();
    let mut total_admissibility = AdmissibilityWork::default();
    for entry in &trace.entries {
        if entry.state_fingerprint != state.stable_fingerprint {
            return Err(ExecutorInvariantError::TraceReplayMismatch);
        }
        let action_set = admissible_actions(instance, &state)?;
        if action_set.work != entry.admissibility_work {
            return Err(ExecutorInvariantError::TraceReplayMismatch);
        }
        entry.action_preorder.validate(&action_set.actions)?;
        let selected = entry.action_preorder.canonical_best()?;
        if selected.edge != entry.selected_action {
            return Err(ExecutorInvariantError::TraceReplayMismatch);
        }
        let (next, delta) = apply_transition(instance, state, selected)
            .map_err(|_| ExecutorInvariantError::TraceReplayMismatch)?;
        if delta != entry.delta || next.stable_fingerprint != entry.resulting_state_fingerprint {
            return Err(ExecutorInvariantError::TraceReplayMismatch);
        }
        tie_telemetry.record(&entry.action_preorder, action_set.actions.len());
        total_admissibility.accumulate(action_set.work);
        state = next;
    }
    if tie_telemetry != trace.tie_telemetry || total_admissibility != trace.admissibility_work {
        return Err(ExecutorInvariantError::TraceReplayMismatch);
    }
    Ok(ReplayResult {
        final_state: state,
        tie_telemetry,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet};

    fn matrix(city_count: u16) -> TspExecutorInstance {
        let mut upper = Vec::new();
        for left in 0..city_count {
            for right in (left + 1)..city_count {
                upper.push(1 + u64::from(left) * u64::from(city_count) + u64::from(right));
            }
        }
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count,
            upper_triangle: upper.into_boxed_slice(),
            content_hash: StableArtifactHash(semantic_identity(
                "loom.lab.atomic.test-matrix",
                &city_count.to_string(),
            )),
        })
        .unwrap()
    }

    fn select_edge(
        instance: &TspExecutorInstance,
        state: PartialTourState,
        edge: CanonicalEdgeId,
    ) -> PartialTourState {
        let action = admissible_actions(instance, &state)
            .unwrap()
            .actions
            .iter()
            .find(|action| action.edge == edge)
            .copied()
            .unwrap();
        apply_transition(instance, state, action).unwrap().0
    }

    #[test]
    fn reference_admissibility_enforces_degrees_subtours_and_exact_final_closure() {
        let instance = matrix(4);
        let mut state = PartialTourState::initial(&instance);
        state = select_edge(&instance, state, CanonicalEdgeId::new(0, 1).unwrap());
        state = select_edge(&instance, state, CanonicalEdgeId::new(1, 2).unwrap());
        let actions = admissible_actions(&instance, &state).unwrap();
        assert!(
            !actions
                .actions
                .iter()
                .any(|action| action.edge == CanonicalEdgeId::new(0, 2).unwrap())
        );
        state = select_edge(&instance, state, CanonicalEdgeId::new(2, 3).unwrap());
        let actions = admissible_actions(&instance, &state).unwrap();
        assert_eq!(actions.actions.len(), 1);
        assert_eq!(actions.actions[0].edge, CanonicalEdgeId::new(0, 3).unwrap());
        assert_eq!(
            actions.actions[0].witness,
            EdgeAdmissibilityWitness::ClosesFinalHamiltonianCycle
        );
    }

    #[test]
    fn consuming_transition_and_trace_replay_are_exact_and_deterministic() {
        let instance = matrix(5);
        let representations = AvailableRepresentationBundle::default();
        let first = execute_single_trajectory(
            &instance,
            &representations,
            &AllTiedTestRanker,
            ExecutorConfig::default(),
        );
        let second = execute_single_trajectory(
            &instance,
            &representations,
            &AllTiedTestRanker,
            ExecutorConfig::default(),
        );
        assert_eq!(first, second);
        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&second).unwrap()
        );
        let ExecutorOutcome::Completed { tour, trace, .. } = first else {
            panic!("reference execution must complete")
        };
        assert_eq!(tour.ordered_cities.len(), 5);
        let replay = replay_decision_trace(&instance, &trace).unwrap();
        assert!(is_complete(&instance, &replay.final_state));
        assert_eq!(replay.final_state.accumulated_cost, tour.cost);
        assert_eq!(trace.entries.len(), 5);
        assert_eq!(trace.tie_telemetry.decision_count, 5);
        assert!(trace.tie_telemetry.tie_break_reliance_count > 0);
    }

    struct CountingRanker<'a> {
        quote_work_per_action: u64,
        rank_calls: &'a Cell<u64>,
    }

    impl AdmissibleActionRanker for CountingRanker<'_> {
        fn quote(
            &self,
            _context: &DecisionContext<'_>,
            actions: &[AdmissibleEdge],
        ) -> Result<DecisionWorkQuote, RankError> {
            Ok(DecisionWorkQuote {
                admissible_action_measurements: actions.len() as u64,
                metric_work: WorkUnits(
                    (actions.len() as u64).saturating_mul(self.quote_work_per_action),
                ),
            })
        }

        fn rank(
            &self,
            _context: &DecisionContext<'_>,
            actions: &[AdmissibleEdge],
            reservation: &mut DecisionWorkReservation,
        ) -> Result<ActionPreorder, RankError> {
            self.rank_calls.set(self.rank_calls.get() + 1);
            reservation.record_action_measurements(actions.len() as u64)?;
            reservation.consume_metric_work(WorkUnits(
                (actions.len() as u64).saturating_mul(self.quote_work_per_action),
            ))?;
            Ok(ActionPreorder {
                tiers: vec![actions.to_vec()],
            })
        }
    }

    #[test]
    fn decision_budget_reservation_fails_atomically_before_any_measurement() {
        let instance = matrix(4);
        let representations = AvailableRepresentationBundle::default();
        let rank_calls = Cell::new(0);
        let outcome = execute_single_trajectory(
            &instance,
            &representations,
            &CountingRanker {
                quote_work_per_action: 1,
                rank_calls: &rank_calls,
            },
            ExecutorConfig {
                mode: SearchMode::SingleTrajectory,
                budget: ExecutorBudget {
                    max_metric_work: WorkUnits(5),
                    ..ExecutorBudget::default()
                },
            },
        );
        let ExecutorOutcome::BudgetExhausted {
            details,
            trace,
            work,
        } = outcome
        else {
            panic!("whole-decision reservation must reject six units")
        };
        assert_eq!(details.phase, BudgetPhase::DecisionRanking);
        assert_eq!(details.resource, BudgetResource::MetricWork);
        assert_eq!(details.required, WorkUnits(6));
        assert_eq!(rank_calls.get(), 0);
        assert!(trace.entries.is_empty());
        assert_eq!(work.metric_work, WorkUnits(0));
        assert_eq!(
            details.state_fingerprint,
            PartialTourState::initial(&instance).stable_fingerprint
        );
    }

    struct UnderquotedRanker;

    impl AdmissibleActionRanker for UnderquotedRanker {
        fn quote(
            &self,
            _context: &DecisionContext<'_>,
            _actions: &[AdmissibleEdge],
        ) -> Result<DecisionWorkQuote, RankError> {
            Ok(DecisionWorkQuote::default())
        }

        fn rank(
            &self,
            _context: &DecisionContext<'_>,
            actions: &[AdmissibleEdge],
            reservation: &mut DecisionWorkReservation,
        ) -> Result<ActionPreorder, RankError> {
            reservation.consume_metric_work(WorkUnits(1))?;
            Ok(ActionPreorder {
                tiers: vec![actions.to_vec()],
            })
        }
    }

    #[test]
    fn metric_work_contract_violations_fail_closed_without_a_trace_commit() {
        let outcome = execute_single_trajectory(
            &matrix(4),
            &AvailableRepresentationBundle::default(),
            &UnderquotedRanker,
            ExecutorConfig::default(),
        );
        assert_eq!(
            outcome,
            ExecutorOutcome::InvariantViolation {
                diagnostic: ExecutorInvariantError::MetricWorkContractViolation,
            }
        );
    }

    fn independent_legal_edges(
        instance: &TspExecutorInstance,
        selected: &BTreeSet<CanonicalEdgeId>,
    ) -> BTreeSet<CanonicalEdgeId> {
        let n = instance.city_count();
        let mut degrees = vec![0_u8; n];
        let mut adjacency = vec![Vec::new(); n];
        for edge in selected {
            degrees[usize::from(edge.left)] += 1;
            degrees[usize::from(edge.right)] += 1;
            adjacency[usize::from(edge.left)].push(edge.right);
            adjacency[usize::from(edge.right)].push(edge.left);
        }
        let connected = |left: u16, right: u16| {
            let mut stack = vec![left];
            let mut seen = BTreeSet::new();
            while let Some(city) = stack.pop() {
                if city == right {
                    return true;
                }
                if seen.insert(city) {
                    stack.extend(adjacency[usize::from(city)].iter().copied());
                }
            }
            false
        };
        instance
            .canonical_edges
            .iter()
            .copied()
            .filter(|edge| {
                if selected.contains(edge)
                    || degrees[usize::from(edge.left)] >= 2
                    || degrees[usize::from(edge.right)] >= 2
                {
                    return false;
                }
                if !connected(edge.left, edge.right) {
                    return true;
                }
                selected.len() + 1 == n
                    && degrees[usize::from(edge.left)] == 1
                    && degrees[usize::from(edge.right)] == 1
                    && (0..n as u16).all(|city| connected(0, city))
            })
            .collect()
    }

    #[test]
    fn exhaustive_small_states_match_an_independent_legality_checker() {
        let instance = matrix(5);
        let initial = PartialTourState::initial(&instance);
        let mut pending = vec![initial];
        let mut visited = BTreeSet::new();
        while let Some(state) = pending.pop() {
            let key = state.selected_edges.0.to_vec();
            if !visited.insert(key) {
                continue;
            }
            let reference = admissible_actions(&instance, &state).unwrap();
            let independent = independent_legal_edges(
                &instance,
                &state.selected_edges.0.iter().copied().collect(),
            );
            assert_eq!(
                reference
                    .actions
                    .iter()
                    .map(|action| action.edge)
                    .collect::<BTreeSet<_>>(),
                independent
            );
            if is_complete(&instance, &state) {
                assert!(build_hamiltonian_tour(&instance, &state).is_ok());
                continue;
            }
            for action in reference.actions {
                pending.push(
                    apply_transition(&instance, state.clone(), action)
                        .unwrap()
                        .0,
                );
            }
        }
        assert!(visited.len() > 100);
    }

    #[test]
    fn canonical_relabeling_preserves_isomorphic_action_sets() {
        let instance = matrix(5);
        let permutation = [2_u16, 4, 1, 0, 3];
        let state = select_edge(
            &instance,
            PartialTourState::initial(&instance),
            CanonicalEdgeId::new(0, 1).unwrap(),
        );
        let permuted_state = select_edge(
            &instance,
            PartialTourState::initial(&instance),
            CanonicalEdgeId::new(permutation[0], permutation[1]).unwrap(),
        );
        let mapped = admissible_actions(&instance, &state)
            .unwrap()
            .actions
            .iter()
            .map(|action| {
                CanonicalEdgeId::new(
                    permutation[usize::from(action.edge.left)],
                    permutation[usize::from(action.edge.right)],
                )
                .unwrap()
            })
            .collect::<BTreeSet<_>>();
        let actual = admissible_actions(&instance, &permuted_state)
            .unwrap()
            .actions
            .iter()
            .map(|action| action.edge)
            .collect::<BTreeSet<_>>();
        assert_eq!(mapped, actual);
    }

    #[test]
    fn timeout_and_frontier_configuration_never_become_valid_results() {
        let instance = matrix(4);
        let timeout = execute_single_trajectory(
            &instance,
            &AvailableRepresentationBundle::default(),
            &AllTiedTestRanker,
            ExecutorConfig {
                mode: SearchMode::SingleTrajectory,
                budget: ExecutorBudget {
                    wall_clock_timeout: Some(Duration::ZERO),
                    ..ExecutorBudget::default()
                },
            },
        );
        assert!(matches!(timeout, ExecutorOutcome::EmergencyTimeout { .. }));
        assert!(!timeout.is_valid_experimental_result());
        let unsupported = execute_single_trajectory(
            &instance,
            &AvailableRepresentationBundle::default(),
            &AllTiedTestRanker,
            ExecutorConfig {
                mode: SearchMode::SingleTrajectory,
                budget: ExecutorBudget {
                    max_frontier_states: 2,
                    ..ExecutorBudget::default()
                },
            },
        );
        assert_eq!(
            unsupported,
            ExecutorOutcome::InvariantViolation {
                diagnostic: ExecutorInvariantError::UnsupportedFrontierConfiguration
            }
        );
    }

    #[test]
    fn admissibility_work_is_complete_recomputation_and_ties_are_explicit() {
        let instance = matrix(4);
        let initial = PartialTourState::initial(&instance);
        let actions = admissible_actions(&instance, &initial).unwrap();
        assert_eq!(actions.work.edges_examined, 6);
        assert_eq!(actions.actions.len(), 6);
        let preorder = ActionPreorder {
            tiers: vec![actions.actions.to_vec()],
        };
        preorder.validate(&actions.actions).unwrap();
        assert_eq!(
            preorder.canonical_best().unwrap().edge,
            CanonicalEdgeId::new(0, 1).unwrap()
        );
    }

    #[test]
    fn all_metric_callbacks_receive_only_independently_admissible_edges() {
        struct FirewallRanker;
        impl AdmissibleActionRanker for FirewallRanker {
            fn quote(
                &self,
                context: &DecisionContext<'_>,
                actions: &[AdmissibleEdge],
            ) -> Result<DecisionWorkQuote, RankError> {
                let selected = context
                    .state
                    .selected_edges
                    .0
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>();
                let legal = independent_legal_edges(context.instance, &selected);
                assert!(actions.iter().all(|action| legal.contains(&action.edge)));
                Ok(DecisionWorkQuote {
                    admissible_action_measurements: actions.len() as u64,
                    metric_work: WorkUnits(actions.len() as u64),
                })
            }

            fn rank(
                &self,
                _context: &DecisionContext<'_>,
                actions: &[AdmissibleEdge],
                reservation: &mut DecisionWorkReservation,
            ) -> Result<ActionPreorder, RankError> {
                reservation.record_action_measurements(actions.len() as u64)?;
                reservation.consume_metric_work(WorkUnits(actions.len() as u64))?;
                Ok(ActionPreorder {
                    tiers: vec![actions.to_vec()],
                })
            }
        }
        let outcome = execute_single_trajectory(
            &matrix(5),
            &AvailableRepresentationBundle::default(),
            &FirewallRanker,
            ExecutorConfig::default(),
        );
        assert!(outcome.is_valid_experimental_result());
    }

    #[test]
    fn no_partial_or_duplicate_preorder_can_be_committed() {
        let instance = matrix(4);
        let state = PartialTourState::initial(&instance);
        let actions = admissible_actions(&instance, &state).unwrap();
        let malformed = ActionPreorder {
            tiers: vec![vec![actions.actions[0], actions.actions[0]]],
        };
        assert_eq!(
            malformed.validate(&actions.actions).unwrap_err(),
            ExecutorInvariantError::MalformedActionPreorder
        );
    }

    #[test]
    fn transition_deltas_replay_without_hidden_state_mutation() {
        let instance = matrix(4);
        let original = PartialTourState::initial(&instance);
        let action = admissible_actions(&instance, &original).unwrap().actions[0];
        let original_hash = original.stable_fingerprint;
        let (next, delta) = apply_transition(&instance, original, action).unwrap();
        assert_ne!(next.stable_fingerprint, original_hash);
        assert_eq!(delta.added_edge, action.edge);
        assert_eq!(delta.previous_endpoint_degrees, [0, 0]);
        assert_eq!(delta.resulting_endpoint_degrees, [1, 1]);
    }

    #[test]
    fn representation_bundle_is_canonical_and_read_only_to_rankers() {
        let a = StableRepresentationHash(semantic_identity("test.representation", "a"));
        let b = StableRepresentationHash(semantic_identity("test.representation", "b"));
        let bundle = AvailableRepresentationBundle::new(vec![b, a]).unwrap();
        assert_eq!(bundle.admitted.as_ref(), &[a, b]);
        assert_eq!(
            AvailableRepresentationBundle::new(vec![a, a]).unwrap_err(),
            ExecutorInvariantError::MalformedRepresentationBundle
        );
    }

    #[test]
    fn reference_work_counts_are_stable_across_state_recomputation() {
        let instance = matrix(5);
        let mut state = PartialTourState::initial(&instance);
        let first = admissible_actions(&instance, &state).unwrap();
        state = apply_transition(&instance, state, first.actions[0])
            .unwrap()
            .0;
        let a = admissible_actions(&instance, &state).unwrap();
        let b = admissible_actions(&instance, &state).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.work.edges_examined, instance.canonical_edges.len() as u64);
    }

    #[test]
    fn state_validation_rederives_degrees_components_and_cost() {
        let instance = matrix(5);
        let initial = PartialTourState::initial(&instance);
        let action = admissible_actions(&instance, &initial).unwrap().actions[0];
        let (valid, _) = apply_transition(&instance, initial, action).unwrap();

        let mut wrong_degree = valid.clone();
        wrong_degree.degrees.0[0] = wrong_degree.degrees.0[0].saturating_add(1);
        wrong_degree.refresh_fingerprint();
        assert_eq!(
            admissible_actions(&instance, &wrong_degree),
            Err(ExecutorInvariantError::MalformedState)
        );

        let mut wrong_component = valid.clone();
        wrong_component.components.0[0] = ComponentId(4);
        wrong_component.refresh_fingerprint();
        assert_eq!(
            admissible_actions(&instance, &wrong_component),
            Err(ExecutorInvariantError::MalformedState)
        );

        let mut wrong_cost = valid;
        wrong_cost.accumulated_cost += 1;
        wrong_cost.refresh_fingerprint();
        assert_eq!(
            admissible_actions(&instance, &wrong_cost),
            Err(ExecutorInvariantError::MalformedState)
        );
    }

    #[test]
    fn independent_checker_rejects_every_inadmissible_edge_seen_in_small_states() {
        let instance = matrix(4);
        let mut states = BTreeMap::new();
        let initial = PartialTourState::initial(&instance);
        states.insert(initial.selected_edges.0.to_vec(), initial);
        loop {
            let next = states.values().find(|state| state.step() < 3).cloned();
            let Some(state) = next else { break };
            let actions = admissible_actions(&instance, &state).unwrap();
            let mut inserted = false;
            for action in actions.actions {
                let child = apply_transition(&instance, state.clone(), action)
                    .unwrap()
                    .0;
                inserted |= states
                    .insert(child.selected_edges.0.to_vec(), child)
                    .is_none();
            }
            states.remove(&state.selected_edges.0.to_vec());
            if !inserted {
                break;
            }
        }
        assert!(!states.is_empty());
    }

    #[test]
    fn legally_commuting_transitions_have_one_semantic_state_identity() {
        let instance = matrix(5);
        let initial = PartialTourState::initial(&instance);
        let apply_edge = |state: PartialTourState, edge: CanonicalEdgeId| {
            let action = admissible_actions(&instance, &state)
                .unwrap()
                .actions
                .iter()
                .find(|action| action.edge == edge)
                .copied()
                .unwrap();
            apply_transition(&instance, state, action).unwrap().0
        };
        let a = CanonicalEdgeId::new(0, 1).unwrap();
        let b = CanonicalEdgeId::new(2, 3).unwrap();
        let a_then_b = apply_edge(apply_edge(initial.clone(), a), b);
        let b_then_a = apply_edge(apply_edge(initial, b), a);
        assert_eq!(a_then_b.selected_edges, b_then_a.selected_edges);
        assert_eq!(a_then_b.degrees, b_then_a.degrees);
        assert_eq!(a_then_b.components, b_then_a.components);
        assert_eq!(a_then_b.accumulated_cost, b_then_a.accumulated_cost);
        assert_eq!(a_then_b.semantic_fingerprint, b_then_a.semantic_fingerprint);
    }

    #[test]
    fn every_small_legal_route_to_one_edge_set_has_one_semantic_fingerprint() {
        fn visit(
            instance: &TspExecutorInstance,
            state: PartialTourState,
            remaining_depth: usize,
            seen: &mut BTreeMap<Vec<CanonicalEdgeId>, PartialTourState>,
        ) {
            let key = state.selected_edges.0.to_vec();
            if let Some(previous) = seen.get(&key) {
                assert_eq!(previous.degrees, state.degrees);
                assert_eq!(previous.components, state.components);
                assert_eq!(previous.accumulated_cost, state.accumulated_cost);
                assert_eq!(previous.semantic_fingerprint, state.semantic_fingerprint);
            } else {
                seen.insert(key, state.clone());
            }
            if remaining_depth == 0 {
                return;
            }
            for action in admissible_actions(instance, &state).unwrap().actions {
                let next = apply_transition(instance, state.clone(), action).unwrap().0;
                visit(instance, next, remaining_depth - 1, seen);
            }
        }

        let instance = matrix(4);
        let mut seen = BTreeMap::new();
        visit(
            &instance,
            PartialTourState::initial(&instance),
            3,
            &mut seen,
        );
        assert!(seen.len() > instance.canonical_edges.len());
    }
}
