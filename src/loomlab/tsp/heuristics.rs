use crate::loomlab::fingerprint::{
    StableDecisionOperatorFingerprint, StableDecisionVocabularyHash,
    StableRepresentationSchemaFingerprint, semantic_identity,
};
use crate::loomlab::metrics::{ReuseScope, WorkUnits};
use crate::loomlab::representation::{MinimumSpanningTree, SymmetricDistanceMatrix, WeightedEdge};
use crate::loomlab::tsp::{
    CuratedTspKnowledgeSource, ExactTspError, is_finite_metric, matrix_distance, tour_cost,
    validate_tour,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TspDecisionOperator {
    NearestNeighbor,
    /// Historical v1 ID-first insertion; preserved only for recorded-corpus reproduction.
    /// Use GlobalCheapestInsertionV2 for minimum increase at every insertion.
    CheapestInsertion,
    FarthestInsertion,
    NearestNeighborThenTwoOpt,
    /// Historical v1 insertion followed by strict2-opt; stable identity is frozen.
    CheapestInsertionThenTwoOpt,
    FarthestInsertionThenTwoOpt,
    MultiStartNearestNeighbor,
    MstPreorderDoubleTree,
    MultiFragmentShortestLink,
    MultiStartNearestNeighborThenTwoOpt,
    MstPreorderDoubleTreeThenTwoOpt,
    MultiFragmentShortestLinkThenTwoOpt,
    /// Corrected all-candidate insertion with a distinct versioned identity.
    GlobalCheapestInsertionV2,
    GlobalCheapestInsertionV2ThenTwoOpt,
}

impl TspDecisionOperator {
    pub const LEGACY: [Self; 6] = [
        Self::NearestNeighbor,
        Self::CheapestInsertion,
        Self::FarthestInsertion,
        Self::NearestNeighborThenTwoOpt,
        Self::CheapestInsertionThenTwoOpt,
        Self::FarthestInsertionThenTwoOpt,
    ];

    /// Frozen historical vocabulary. Adding V2 must not change v1 reports.
    pub const V1: [Self; 12] = [
        Self::NearestNeighbor,
        Self::CheapestInsertion,
        Self::FarthestInsertion,
        Self::NearestNeighborThenTwoOpt,
        Self::CheapestInsertionThenTwoOpt,
        Self::FarthestInsertionThenTwoOpt,
        Self::MultiStartNearestNeighbor,
        Self::MstPreorderDoubleTree,
        Self::MultiFragmentShortestLink,
        Self::MultiStartNearestNeighborThenTwoOpt,
        Self::MstPreorderDoubleTreeThenTwoOpt,
        Self::MultiFragmentShortestLinkThenTwoOpt,
    ];

    /// Backward-compatible alias of the frozen historical vocabulary.
    pub const ALL: [Self; 12] = Self::V1;

    /// Explicit opt-in vocabulary; the historical12 identities retain their order.
    pub const ALL_V2: [Self; 14] = [
        Self::NearestNeighbor,
        Self::CheapestInsertion,
        Self::FarthestInsertion,
        Self::NearestNeighborThenTwoOpt,
        Self::CheapestInsertionThenTwoOpt,
        Self::FarthestInsertionThenTwoOpt,
        Self::MultiStartNearestNeighbor,
        Self::MstPreorderDoubleTree,
        Self::MultiFragmentShortestLink,
        Self::MultiStartNearestNeighborThenTwoOpt,
        Self::MstPreorderDoubleTreeThenTwoOpt,
        Self::MultiFragmentShortestLinkThenTwoOpt,
        Self::GlobalCheapestInsertionV2,
        Self::GlobalCheapestInsertionV2ThenTwoOpt,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::GlobalCheapestInsertionV2 => {
                "global_cheapest_insertion_v2_start_zero_nearest_seed"
            }
            Self::GlobalCheapestInsertionV2ThenTwoOpt => {
                "global_cheapest_insertion_v2_start_zero_nearest_seed_then_two_opt"
            }
            Self::NearestNeighbor => "nearest_neighbor_start_zero",
            Self::CheapestInsertion => "cheapest_insertion_start_zero_nearest_seed",
            Self::FarthestInsertion => "farthest_insertion_start_zero_nearest_seed",
            Self::NearestNeighborThenTwoOpt => "nearest_neighbor_start_zero_then_two_opt",
            Self::CheapestInsertionThenTwoOpt => {
                "cheapest_insertion_start_zero_nearest_seed_then_two_opt"
            }
            Self::FarthestInsertionThenTwoOpt => {
                "farthest_insertion_start_zero_nearest_seed_then_two_opt"
            }
            Self::MultiStartNearestNeighbor => "multi_start_nearest_neighbor",
            Self::MstPreorderDoubleTree => "mst_preorder_double_tree",
            Self::MultiFragmentShortestLink => "multi_fragment_shortest_link",
            Self::MultiStartNearestNeighborThenTwoOpt => {
                "multi_start_nearest_neighbor_then_two_opt"
            }
            Self::MstPreorderDoubleTreeThenTwoOpt => "mst_preorder_double_tree_then_two_opt",
            Self::MultiFragmentShortestLinkThenTwoOpt => {
                "multi_fragment_shortest_link_then_two_opt"
            }
        }
    }

    pub const fn uses_two_opt(self) -> bool {
        matches!(
            self,
            Self::NearestNeighborThenTwoOpt
                | Self::CheapestInsertionThenTwoOpt
                | Self::FarthestInsertionThenTwoOpt
                | Self::MultiStartNearestNeighborThenTwoOpt
                | Self::MstPreorderDoubleTreeThenTwoOpt
                | Self::MultiFragmentShortestLinkThenTwoOpt
                | Self::GlobalCheapestInsertionV2ThenTwoOpt
        )
    }

    pub const fn requires_mst(self) -> bool {
        matches!(
            self,
            Self::MstPreorderDoubleTree | Self::MstPreorderDoubleTreeThenTwoOpt
        )
    }

    pub fn stable_identity(self) -> StableDecisionOperatorFingerprint {
        StableDecisionOperatorFingerprint(semantic_identity("loom.lab.tsp.decision", self.name()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeterministicWorkModel {
    CountedPrimitiveSteps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefinementContract {
    StrictTwoOpt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionSemanticContract {
    pub produces_hamiltonian_cycle: bool,
    pub deterministic_tie_breaking: bool,
    pub requires_metric: bool,
    pub refinement_contract: Option<RefinementContract>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionAcquisitionPlan {
    pub standalone_representation_work: WorkUnits,
    pub reuse_scope: ReuseScope,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionOperatorDescriptor {
    pub operator: TspDecisionOperator,
    pub semantic_identity: StableDecisionOperatorFingerprint,
    pub stable_name: &'static str,
    pub required_representations: Box<[StableRepresentationSchemaFingerprint]>,
    pub acquisition_plan: DecisionAcquisitionPlan,
    pub deterministic_work_model: DeterministicWorkModel,
    pub semantic_contract: DecisionSemanticContract,
}

/// Implements `impl:LAB-TSP-DECISION-CONTRACT`.
pub fn decision_operator_descriptors(
    knowledge: &CuratedTspKnowledgeSource,
) -> Box<[DecisionOperatorDescriptor]> {
    descriptors_for_operators(knowledge, &TspDecisionOperator::V1)
}

/// Opt in to the corrected versioned methods without changing historical v1 identity.
pub fn decision_operator_descriptors_v2(
    knowledge: &CuratedTspKnowledgeSource,
) -> Box<[DecisionOperatorDescriptor]> {
    descriptors_for_operators(knowledge, &TspDecisionOperator::ALL_V2)
}

fn descriptors_for_operators(
    knowledge: &CuratedTspKnowledgeSource,
    operators: &[TspDecisionOperator],
) -> Box<[DecisionOperatorDescriptor]> {
    operators
        .iter()
        .copied()
        .map(|operator| {
            let mut required = vec![knowledge.schema_fingerprint(knowledge.schemas.matrix)];
            if operator.requires_mst() {
                required.push(knowledge.schema_fingerprint(knowledge.schemas.metric));
                required.push(knowledge.schema_fingerprint(knowledge.schemas.mst));
            }
            DecisionOperatorDescriptor {
                operator,
                semantic_identity: operator.stable_identity(),
                stable_name: operator.name(),
                required_representations: required.into_boxed_slice(),
                acquisition_plan: DecisionAcquisitionPlan {
                    standalone_representation_work: WorkUnits(u64::from(operator.requires_mst())),
                    reuse_scope: ReuseScope::PerInstanceRepresentation,
                },
                deterministic_work_model: DeterministicWorkModel::CountedPrimitiveSteps,
                semantic_contract: DecisionSemanticContract {
                    produces_hamiltonian_cycle: true,
                    deterministic_tie_breaking: true,
                    requires_metric: operator.requires_mst(),
                    refinement_contract: operator
                        .uses_two_opt()
                        .then_some(RefinementContract::StrictTwoOpt),
                },
            }
        })
        .collect()
}

pub fn decision_vocabulary_hash(
    descriptors: &[DecisionOperatorDescriptor],
) -> StableDecisionVocabularyHash {
    let mut descriptors = descriptors.iter().collect::<Vec<_>>();
    descriptors.sort_unstable_by_key(|descriptor| descriptor.semantic_identity);
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.decision-vocabulary");
    writer.write_len(descriptors.len());
    for descriptor in descriptors {
        descriptor.semantic_identity.0.write_canonical(&mut writer);
        writer.write_len(descriptor.required_representations.len());
        for schema in &descriptor.required_representations {
            schema.0.write_canonical(&mut writer);
        }
        writer.write_u64(descriptor.acquisition_plan.standalone_representation_work.0);
        writer.write_u8(u8::from(descriptor.semantic_contract.requires_metric));
        writer.write_u8(u8::from(
            descriptor.semantic_contract.refinement_contract.is_some(),
        ));
    }
    StableDecisionVocabularyHash(writer.finish())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeuristicTour {
    pub operator: TspDecisionOperator,
    pub tour: Box<[u16]>,
    pub cost: u64,
    pub deterministic_work: u64,
    pub allocations: u64,
    pub peak_bytes: u64,
    pub representation_work: u64,
    pub metric_work: u64,
    pub construction_trace: DecisionConstructionTrace,
    pub two_opt_trace: Option<TwoOptTrace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DecisionConstructionTrace {
    NearestNeighborStartZero,
    /// Historical v1 construction; not a minimum-increase-at-every-step claim.
    InsertionStartZero {
        farthest: bool,
    },
    GlobalCheapestInsertionV2StartZero,
    MultiStartNearestNeighbor(MultiStartNearestNeighborTrace),
    MstPreorderDoubleTree(MstPreorderTrace),
    MultiFragmentShortestLink(MultiFragmentTrace),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MultiStartTrial {
    pub start_city: u16,
    pub canonical_tour: Box<[u16]>,
    pub cost: u64,
    pub work: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MultiStartNearestNeighborTrace {
    pub starts_evaluated: u16,
    pub winning_start: u16,
    pub trials: Box<[MultiStartTrial]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MstPreorderTrace {
    pub root_city: u16,
    pub canonical_child_order: Box<[Box<[u16]>]>,
    pub doubled_walk: Box<[u16]>,
    pub preorder_work: u64,
    pub shortcut_work: u64,
    pub mst_acquisition_work: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MultiFragmentTrace {
    pub edges_considered: u64,
    pub sort_comparisons: u64,
    pub degree_rejections: u64,
    pub premature_cycle_rejections: u64,
    pub accepted_edges: Box<[WeightedEdge]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwoOptCommitWitness {
    pub reversal_left: u16,
    pub reversal_right: u16,
    pub removed_edges: [(u16, u16); 2],
    pub inserted_edges: [(u16, u16); 2],
    pub cost_before: u64,
    pub predicted_cost_after: u64,
    pub recomputed_cost_after: u64,
    pub tour_after: Box<[u16]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TwoOptTrace {
    pub iterations: u64,
    pub candidate_swaps_examined: u64,
    pub improving_swaps_found: u64,
    pub swaps_committed: u64,
    pub initial_cost: u64,
    pub final_cost: u64,
    pub commits: Box<[TwoOptCommitWitness]>,
}

/// Implements `impl:LAB-TSP-HEURISTICS`.
pub fn run_heuristic(
    matrix: &SymmetricDistanceMatrix,
    operator: TspDecisionOperator,
) -> Result<HeuristicTour, ExactTspError> {
    run_grounded_heuristic(matrix, None, operator)
}

/// Runs a decision against the exact admitted representations declared by its
/// descriptor. MST-based decisions fail closed when no admitted MST is passed.
pub fn run_grounded_heuristic(
    matrix: &SymmetricDistanceMatrix,
    mst: Option<&MinimumSpanningTree>,
    operator: TspDecisionOperator,
) -> Result<HeuristicTour, ExactTspError> {
    let (base, mut work, representation_work, construction_trace) = match operator {
        TspDecisionOperator::NearestNeighbor | TspDecisionOperator::NearestNeighborThenTwoOpt => {
            let (tour, work) = nearest_neighbor_from(matrix, 0)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::NearestNeighborStartZero,
            ))
        }
        TspDecisionOperator::GlobalCheapestInsertionV2
        | TspDecisionOperator::GlobalCheapestInsertionV2ThenTwoOpt => {
            let (tour, work) = insertion(matrix, false)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::GlobalCheapestInsertionV2StartZero,
            ))
        }
        TspDecisionOperator::CheapestInsertion
        | TspDecisionOperator::CheapestInsertionThenTwoOpt => {
            let (tour, work) = insertion_v1_compat(matrix, false)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::InsertionStartZero { farthest: false },
            ))
        }
        TspDecisionOperator::FarthestInsertion
        | TspDecisionOperator::FarthestInsertionThenTwoOpt => {
            let (tour, work) = insertion_v1_compat(matrix, true)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::InsertionStartZero { farthest: true },
            ))
        }
        TspDecisionOperator::MultiStartNearestNeighbor
        | TspDecisionOperator::MultiStartNearestNeighborThenTwoOpt => {
            let (tour, work, trace) = multi_start_nearest_neighbor(matrix)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::MultiStartNearestNeighbor(trace),
            ))
        }
        TspDecisionOperator::MstPreorderDoubleTree
        | TspDecisionOperator::MstPreorderDoubleTreeThenTwoOpt => {
            let mst = mst.ok_or(ExactTspError::MissingDecisionRepresentation)?;
            if !is_finite_metric(matrix) {
                return Err(ExactTspError::MissingDecisionRepresentation);
            }
            let (tour, work, trace) = mst_preorder_double_tree(matrix, mst)?;
            Ok((
                tour,
                work,
                1,
                DecisionConstructionTrace::MstPreorderDoubleTree(trace),
            ))
        }
        TspDecisionOperator::MultiFragmentShortestLink
        | TspDecisionOperator::MultiFragmentShortestLinkThenTwoOpt => {
            let (tour, work, trace) = multi_fragment_shortest_link(matrix)?;
            Ok((
                tour,
                work,
                0,
                DecisionConstructionTrace::MultiFragmentShortestLink(trace),
            ))
        }
    }?;
    let initial_tour = base.clone();
    let (tour, two_opt_trace) = if operator.uses_two_opt() {
        let (improved, trace) = two_opt(matrix, base)?;
        work += trace.candidate_swaps_examined;
        StrictTwoOptRefinementValidator::validate(matrix, &initial_tour, &improved, &trace)?;
        (improved, Some(trace))
    } else {
        (base, None)
    };
    validate_tour(matrix, &tour)?;
    Ok(HeuristicTour {
        operator,
        cost: tour_cost(matrix, &tour)?,
        peak_bytes: (tour.len() * std::mem::size_of::<u16>()) as u64,
        allocations: 1,
        representation_work,
        metric_work: 0,
        construction_trace,
        tour: tour.into_boxed_slice(),
        deterministic_work: work,
        two_opt_trace,
    })
}

fn nearest_neighbor_from(
    matrix: &SymmetricDistanceMatrix,
    start: usize,
) -> Result<(Vec<u16>, u64), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 || start >= n {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let mut visited = vec![false; n];
    visited[start] = true;
    let mut tour = vec![start as u16];
    let mut work = 0;
    while tour.len() < n {
        let current = usize::from(*tour.last().unwrap());
        let mut best = None;
        for city in 0..n {
            if visited[city] {
                continue;
            }
            work += 1;
            let candidate = (matrix_distance(matrix, current, city), city);
            if best.is_none_or(|existing| candidate < existing) {
                best = Some(candidate);
            }
        }
        let city = best.unwrap().1;
        visited[city] = true;
        tour.push(city as u16);
    }
    Ok((tour, work))
}

fn canonicalize_cycle(tour: &[u16]) -> Vec<u16> {
    let zero = tour.iter().position(|city| *city == 0).expect("city zero");
    let forward = (0..tour.len())
        .map(|offset| tour[(zero + offset) % tour.len()])
        .collect::<Vec<_>>();
    let reverse = (0..tour.len())
        .map(|offset| tour[(zero + tour.len() - offset) % tour.len()])
        .collect::<Vec<_>>();
    forward.min(reverse)
}

/// Implements `impl:LAB-TSP-MULTI-START`.
fn multi_start_nearest_neighbor(
    matrix: &SymmetricDistanceMatrix,
) -> Result<(Vec<u16>, u64, MultiStartNearestNeighborTrace), ExactTspError> {
    let n = usize::from(matrix.city_count);
    let mut trials = Vec::with_capacity(n);
    for start in 0..n {
        let (tour, work) = nearest_neighbor_from(matrix, start)?;
        let canonical = canonicalize_cycle(&tour);
        let cost = tour_cost(matrix, &canonical)?;
        trials.push(MultiStartTrial {
            start_city: start as u16,
            canonical_tour: canonical.into_boxed_slice(),
            cost,
            work,
        });
    }
    let winner = trials
        .iter()
        .min_by(|left, right| {
            (left.cost, left.canonical_tour.as_ref(), left.start_city).cmp(&(
                right.cost,
                right.canonical_tour.as_ref(),
                right.start_city,
            ))
        })
        .ok_or(ExactTspError::InvalidDecisionTrace)?;
    let winning_start = winner.start_city;
    let tour = winner.canonical_tour.to_vec();
    let work = trials.iter().map(|trial| trial.work).sum();
    Ok((
        tour,
        work,
        MultiStartNearestNeighborTrace {
            starts_evaluated: n as u16,
            winning_start,
            trials: trials.into_boxed_slice(),
        },
    ))
}

// SOURCE: Exact v1 body from491cc54, including late sort key evaluations and
// saturating ranking. This compatibility path reproduces recorded v1 evidence;
// it is not the corrected global-minimum-increase algorithm. Do not silently
// modernize its sort or work counter: that would change its frozen identity.
fn insertion_v1_compat(
    matrix: &SymmetricDistanceMatrix,
    farthest: bool,
) -> Result<(Vec<u16>, u64), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let first = (1..n)
        .map(|city| (matrix_distance(matrix, 0, city), city))
        .min()
        .unwrap()
        .1;
    let mut cycle = vec![0_u16, first as u16];
    let mut remaining = (1..n).filter(|city| *city != first).collect::<Vec<_>>();
    let mut work = (n - 1) as u64;
    while !remaining.is_empty() {
        let city = if farthest {
            remaining
                .iter()
                .copied()
                .map(|candidate| {
                    let nearest = cycle
                        .iter()
                        .map(|member| {
                            work += 1;
                            matrix_distance(matrix, candidate, usize::from(*member))
                        })
                        .min()
                        .unwrap();
                    (nearest, std::cmp::Reverse(candidate))
                })
                .max()
                .unwrap()
                .1
                .0
        } else {
            remaining[0]
        };
        let mut best_position = None;
        for position in 0..cycle.len() {
            work += 1;
            let left = usize::from(cycle[position]);
            let right = usize::from(cycle[(position + 1) % cycle.len()]);
            let increase = matrix_distance(matrix, left, city)
                .checked_add(matrix_distance(matrix, city, right))
                .and_then(|sum| sum.checked_sub(matrix_distance(matrix, left, right)))
                .ok_or(ExactTspError::CostOverflow)?;
            let candidate = (increase, position + 1);
            if best_position.is_none_or(|best| candidate < best) {
                best_position = Some(candidate);
            }
        }
        cycle.insert(best_position.unwrap().1, city as u16);
        remaining.retain(|candidate| *candidate != city);
        if !farthest {
            remaining.sort_unstable_by_key(|candidate| {
                let mut best_increase = u64::MAX;
                for position in 0..cycle.len() {
                    work += 1;
                    let left = usize::from(cycle[position]);
                    let right = usize::from(cycle[(position + 1) % cycle.len()]);
                    let increase = matrix_distance(matrix, left, *candidate)
                        .saturating_add(matrix_distance(matrix, *candidate, right))
                        .saturating_sub(matrix_distance(matrix, left, right));
                    best_increase = best_increase.min(increase);
                }
                (best_increase, *candidate)
            });
        }
    }
    Ok((cycle, work))
}

fn insertion(
    matrix: &SymmetricDistanceMatrix,
    farthest: bool,
) -> Result<(Vec<u16>, u64), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let first = (1..n)
        .map(|city| (matrix_distance(matrix, 0, city), city))
        .min()
        .unwrap()
        .1;
    let mut cycle = vec![0_u16, first as u16];
    let mut remaining = (1..n).filter(|city| *city != first).collect::<Vec<_>>();
    let mut work = (n - 1) as u64;
    while !remaining.is_empty() {
        let city = if farthest {
            remaining
                .iter()
                .copied()
                .map(|candidate| {
                    let nearest = cycle
                        .iter()
                        .map(|member| {
                            work += 1;
                            matrix_distance(matrix, candidate, usize::from(*member))
                        })
                        .min()
                        .unwrap();
                    (nearest, std::cmp::Reverse(candidate))
                })
                .max()
                .unwrap()
                .1
                .0
        } else {
            // Rank every remaining city before each insertion, including
            // the first. Keep city-ID ties deterministic and overflow explicit.
            let mut cheapest = None;
            for &candidate in &remaining {
                for position in 0..cycle.len() {
                    work += 1;
                    let left = usize::from(cycle[position]);
                    let right = usize::from(cycle[(position + 1) % cycle.len()]);
                    let increase = matrix_distance(matrix, left, candidate)
                        .checked_add(matrix_distance(matrix, candidate, right))
                        .and_then(|sum| sum.checked_sub(matrix_distance(matrix, left, right)))
                        .ok_or(ExactTspError::CostOverflow)?;
                    let ranked = (increase, candidate);
                    if cheapest.is_none_or(|best| ranked < best) {
                        cheapest = Some(ranked);
                    }
                }
            }
            cheapest.unwrap().1
        };
        let mut best_position = None;
        for position in 0..cycle.len() {
            work += 1;
            let left = usize::from(cycle[position]);
            let right = usize::from(cycle[(position + 1) % cycle.len()]);
            let increase = matrix_distance(matrix, left, city)
                .checked_add(matrix_distance(matrix, city, right))
                .and_then(|sum| sum.checked_sub(matrix_distance(matrix, left, right)))
                .ok_or(ExactTspError::CostOverflow)?;
            let candidate = (increase, position + 1);
            if best_position.is_none_or(|best| candidate < best) {
                best_position = Some(candidate);
            }
        }
        cycle.insert(best_position.unwrap().1, city as u16);
        remaining.retain(|candidate| *candidate != city);
    }
    Ok((cycle, work))
}

/// Implements `impl:LAB-TSP-MST-DOUBLE-TREE`.
fn mst_preorder_double_tree(
    matrix: &SymmetricDistanceMatrix,
    mst: &MinimumSpanningTree,
) -> Result<(Vec<u16>, u64, MstPreorderTrace), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if usize::from(mst.city_count) != n || mst.edges.len() + 1 != n {
        return Err(ExactTspError::MissingDecisionRepresentation);
    }
    let mut children = vec![Vec::<u16>::new(); n];
    for edge in &mst.edges {
        let left = usize::from(edge.left);
        let right = usize::from(edge.right);
        if left >= n || right >= n {
            return Err(ExactTspError::InvalidDecisionTrace);
        }
        children[left].push(edge.right);
        children[right].push(edge.left);
    }
    for adjacent in &mut children {
        adjacent.sort_unstable();
    }
    let mut doubled_walk = vec![0_u16];
    let mut preorder = Vec::with_capacity(n);
    let mut visited = vec![false; n];
    let mut rooted_children = vec![Vec::<u16>::new(); n];
    let mut work = 0_u64;

    fn walk(
        city: u16,
        children: &[Vec<u16>],
        visited: &mut [bool],
        doubled: &mut Vec<u16>,
        preorder: &mut Vec<u16>,
        rooted_children: &mut [Vec<u16>],
        work: &mut u64,
    ) {
        visited[usize::from(city)] = true;
        preorder.push(city);
        for next in &children[usize::from(city)] {
            *work += 1;
            if visited[usize::from(*next)] {
                continue;
            }
            rooted_children[usize::from(city)].push(*next);
            doubled.push(*next);
            walk(
                *next,
                children,
                visited,
                doubled,
                preorder,
                rooted_children,
                work,
            );
            doubled.push(city);
        }
    }
    walk(
        0,
        &children,
        &mut visited,
        &mut doubled_walk,
        &mut preorder,
        &mut rooted_children,
        &mut work,
    );
    if preorder.len() != n || visited.iter().any(|seen| !seen) {
        return Err(ExactTspError::InvalidDecisionTrace);
    }
    let shortcut_work = doubled_walk.len() as u64;
    work = work.saturating_add(shortcut_work);
    validate_tour(matrix, &preorder)?;
    Ok((
        preorder,
        work,
        MstPreorderTrace {
            root_city: 0,
            canonical_child_order: rooted_children
                .into_iter()
                .map(Vec::into_boxed_slice)
                .collect(),
            doubled_walk: doubled_walk.into_boxed_slice(),
            preorder_work: work - shortcut_work,
            shortcut_work,
            mst_acquisition_work: 1,
        },
    ))
}

/// Implements `impl:LAB-TSP-MULTI-FRAGMENT`.
fn multi_fragment_shortest_link(
    matrix: &SymmetricDistanceMatrix,
) -> Result<(Vec<u16>, u64, MultiFragmentTrace), ExactTspError> {
    let n = usize::from(matrix.city_count);
    if n < 2 {
        return Err(ExactTspError::UnsupportedSize(n));
    }
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    for left in 0..n {
        for right in left + 1..n {
            edges.push(WeightedEdge {
                left: left as u16,
                right: right as u16,
                weight: matrix_distance(matrix, left, right),
            });
        }
    }
    let mut sort_comparisons = 0_u64;
    edges.sort_unstable_by(|left, right| {
        sort_comparisons += 1;
        (left.weight, left.left, left.right).cmp(&(right.weight, right.left, right.right))
    });
    let mut parent = (0..n).collect::<Vec<_>>();
    let mut degree = vec![0_u8; n];
    let mut accepted = Vec::with_capacity(n);
    let mut degree_rejections = 0_u64;
    let mut premature_cycle_rejections = 0_u64;
    let mut edges_considered = 0_u64;

    fn root(parent: &mut [usize], mut item: usize) -> usize {
        while parent[item] != item {
            let grandparent = parent[parent[item]];
            parent[item] = grandparent;
            item = grandparent;
        }
        item
    }

    for edge in edges {
        edges_considered += 1;
        let left = usize::from(edge.left);
        let right = usize::from(edge.right);
        if degree[left] >= 2 || degree[right] >= 2 {
            degree_rejections += 1;
            continue;
        }
        let left_root = root(&mut parent, left);
        let right_root = root(&mut parent, right);
        let closes_final_cycle = accepted.len() == n - 1
            && left_root == right_root
            && degree[left] == 1
            && degree[right] == 1;
        if left_root == right_root && !closes_final_cycle {
            premature_cycle_rejections += 1;
            continue;
        }
        accepted.push(edge);
        degree[left] += 1;
        degree[right] += 1;
        if left_root != right_root {
            parent[right_root] = left_root;
        }
        if accepted.len() == n {
            break;
        }
    }
    if accepted.len() != n || degree.iter().any(|value| *value != 2) {
        return Err(ExactTspError::InvalidDecisionTrace);
    }
    let mut adjacency = vec![Vec::<u16>::new(); n];
    for edge in &accepted {
        adjacency[usize::from(edge.left)].push(edge.right);
        adjacency[usize::from(edge.right)].push(edge.left);
    }
    for adjacent in &mut adjacency {
        adjacent.sort_unstable();
    }
    let mut tour = Vec::with_capacity(n);
    let mut previous = None;
    let mut current = 0_u16;
    for _ in 0..n {
        tour.push(current);
        let next = adjacency[usize::from(current)]
            .iter()
            .copied()
            .find(|candidate| Some(*candidate) != previous)
            .ok_or(ExactTspError::InvalidDecisionTrace)?;
        previous = Some(current);
        current = next;
    }
    if current != 0 {
        return Err(ExactTspError::InvalidDecisionTrace);
    }
    let tour = canonicalize_cycle(&tour);
    validate_tour(matrix, &tour)?;
    let work = sort_comparisons.saturating_add(edges_considered);
    Ok((
        tour,
        work,
        MultiFragmentTrace {
            edges_considered,
            sort_comparisons,
            degree_rejections,
            premature_cycle_rejections,
            accepted_edges: accepted.into_boxed_slice(),
        },
    ))
}

fn two_opt(
    matrix: &SymmetricDistanceMatrix,
    mut tour: Vec<u16>,
) -> Result<(Vec<u16>, TwoOptTrace), ExactTspError> {
    let initial_cost = tour_cost(matrix, &tour)?;
    let mut trace = TwoOptTrace {
        initial_cost,
        ..TwoOptTrace::default()
    };
    let mut commits = Vec::new();
    loop {
        trace.iterations += 1;
        let mut changed = false;
        'search: for left in 1..tour.len() - 1 {
            for right in left + 1..tour.len() {
                trace.candidate_swaps_examined += 1;
                let before = tour_cost(matrix, &tour)?;
                let mut candidate = tour.clone();
                candidate[left..=right].reverse();
                let after = tour_cost(matrix, &candidate)?;
                if after < before {
                    trace.improving_swaps_found += 1;
                    let previous = usize::from(tour[left - 1]);
                    let first = usize::from(tour[left]);
                    let last = usize::from(tour[right]);
                    let next = usize::from(tour[(right + 1) % tour.len()]);
                    let removed = matrix_distance(matrix, previous, first)
                        .checked_add(matrix_distance(matrix, last, next))
                        .ok_or(ExactTspError::CostOverflow)?;
                    let inserted = matrix_distance(matrix, previous, last)
                        .checked_add(matrix_distance(matrix, first, next))
                        .ok_or(ExactTspError::CostOverflow)?;
                    let predicted = before
                        .checked_sub(removed)
                        .and_then(|cost| cost.checked_add(inserted))
                        .ok_or(ExactTspError::CostOverflow)?;
                    commits.push(TwoOptCommitWitness {
                        reversal_left: left as u16,
                        reversal_right: right as u16,
                        removed_edges: [
                            (tour[left - 1], tour[left]),
                            (tour[right], tour[(right + 1) % tour.len()]),
                        ],
                        inserted_edges: [
                            (tour[left - 1], tour[right]),
                            (tour[left], tour[(right + 1) % tour.len()]),
                        ],
                        cost_before: before,
                        predicted_cost_after: predicted,
                        recomputed_cost_after: after,
                        tour_after: candidate.clone().into_boxed_slice(),
                    });
                    trace.swaps_committed += 1;
                    tour = candidate;
                    changed = true;
                    break 'search;
                }
            }
        }
        if !changed {
            break;
        }
    }
    trace.final_cost = tour_cost(matrix, &tour)?;
    trace.commits = commits.into_boxed_slice();
    Ok((tour, trace))
}

pub struct StrictTwoOptRefinementValidator;

impl StrictTwoOptRefinementValidator {
    /// Implements `impl:LAB-TSP-TWO-OPT-VALIDATOR`.
    pub fn validate(
        matrix: &SymmetricDistanceMatrix,
        initial_tour: &[u16],
        final_tour: &[u16],
        trace: &TwoOptTrace,
    ) -> Result<(), ExactTspError> {
        validate_tour(matrix, initial_tour)?;
        validate_tour(matrix, final_tour)?;
        if tour_cost(matrix, initial_tour)? != trace.initial_cost
            || tour_cost(matrix, final_tour)? != trace.final_cost
            || trace.commits.len() as u64 != trace.swaps_committed
            || trace.improving_swaps_found != trace.swaps_committed
        {
            return Err(ExactTspError::InvalidRefinementTrace);
        }
        let mut current = initial_tour.to_vec();
        for commit in &trace.commits {
            let left = usize::from(commit.reversal_left);
            let right = usize::from(commit.reversal_right);
            if !(1..right).contains(&left) || right >= current.len() {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            let before = tour_cost(matrix, &current)?;
            if before != commit.cost_before {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            let expected_removed = [
                (current[left - 1], current[left]),
                (current[right], current[(right + 1) % current.len()]),
            ];
            let expected_inserted = [
                (current[left - 1], current[right]),
                (current[left], current[(right + 1) % current.len()]),
            ];
            if commit.removed_edges != expected_removed
                || commit.inserted_edges != expected_inserted
            {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
            current[left..=right].reverse();
            validate_tour(matrix, &current)?;
            let after = tour_cost(matrix, &current)?;
            if after != commit.predicted_cost_after
                || after != commit.recomputed_cost_after
                || after >= before
                || current.as_slice() != commit.tour_after.as_ref()
            {
                return Err(ExactTspError::InvalidRefinementTrace);
            }
        }
        if current != final_tour
            || trace.final_cost > trace.initial_cost
            || (trace.final_cost == trace.initial_cost && trace.swaps_committed != 0)
            || (trace.swaps_committed > 0 && trace.final_cost >= trace.initial_cost)
        {
            return Err(ExactTspError::InvalidRefinementTrace);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::tsp::{
        DeterministicTspInstance, TspInstanceFamily, graph_from_matrix, minimum_spanning_tree,
    };

    fn input() -> (SymmetricDistanceMatrix, MinimumSpanningTree) {
        let matrix =
            DeterministicTspInstance::for_family(TspInstanceFamily::GeneralFiniteMetric, 71, 8)
                .matrix;
        let mst = minimum_spanning_tree(&graph_from_matrix(&matrix)).unwrap();
        (matrix, mst)
    }

    #[test]
    fn multi_start_nearest_neighbor_evaluates_every_start_once() {
        let (matrix, _) = input();
        let result = run_grounded_heuristic(
            &matrix,
            None,
            TspDecisionOperator::MultiStartNearestNeighbor,
        )
        .unwrap();
        let DecisionConstructionTrace::MultiStartNearestNeighbor(trace) = result.construction_trace
        else {
            panic!("multi-start trace");
        };
        assert_eq!(
            usize::from(trace.starts_evaluated),
            usize::from(matrix.city_count)
        );
        assert_eq!(
            trace
                .trials
                .iter()
                .map(|trial| trial.start_city)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            usize::from(matrix.city_count)
        );
        let winner = trace
            .trials
            .iter()
            .min_by_key(|trial| (trial.cost, trial.canonical_tour.as_ref(), trial.start_city))
            .unwrap();
        assert_eq!(winner.start_city, trace.winning_start);
        assert_eq!(winner.canonical_tour.as_ref(), result.tour.as_ref());
    }

    #[test]
    fn mst_preorder_requires_and_consumes_the_supplied_mst() {
        let (matrix, mst) = input();
        assert_eq!(
            run_grounded_heuristic(&matrix, None, TspDecisionOperator::MstPreorderDoubleTree)
                .unwrap_err(),
            ExactTspError::MissingDecisionRepresentation
        );
        let result = run_grounded_heuristic(
            &matrix,
            Some(&mst),
            TspDecisionOperator::MstPreorderDoubleTree,
        )
        .unwrap();
        let DecisionConstructionTrace::MstPreorderDoubleTree(trace) = result.construction_trace
        else {
            panic!("MST trace");
        };
        assert_eq!(trace.root_city, 0);
        assert_eq!(trace.mst_acquisition_work, 1);
        assert_eq!(result.representation_work, 1);
        assert_eq!(trace.doubled_walk.len(), mst.edges.len() * 2 + 1);
        validate_tour(&matrix, &result.tour).unwrap();
    }

    #[test]
    fn multi_fragment_trace_is_one_degree_two_cycle_without_premature_subtour() {
        let (matrix, _) = input();
        let result = run_grounded_heuristic(
            &matrix,
            None,
            TspDecisionOperator::MultiFragmentShortestLink,
        )
        .unwrap();
        let DecisionConstructionTrace::MultiFragmentShortestLink(trace) = result.construction_trace
        else {
            panic!("multi-fragment trace");
        };
        assert_eq!(trace.accepted_edges.len(), usize::from(matrix.city_count));
        let mut degree = vec![0_u8; usize::from(matrix.city_count)];
        for edge in &trace.accepted_edges {
            degree[usize::from(edge.left)] += 1;
            degree[usize::from(edge.right)] += 1;
            assert!(degree[usize::from(edge.left)] <= 2);
            assert!(degree[usize::from(edge.right)] <= 2);
        }
        assert!(degree.into_iter().all(|value| value == 2));
        assert!(trace.premature_cycle_rejections > 0);
        validate_tour(&matrix, &result.tour).unwrap();
    }

    #[test]
    fn new_refined_decisions_reuse_the_strict_two_opt_contract() {
        let (matrix, mst) = input();
        for operator in [
            TspDecisionOperator::MultiStartNearestNeighborThenTwoOpt,
            TspDecisionOperator::MstPreorderDoubleTreeThenTwoOpt,
            TspDecisionOperator::MultiFragmentShortestLinkThenTwoOpt,
        ] {
            let result = run_grounded_heuristic(&matrix, Some(&mst), operator).unwrap();
            let trace = result.two_opt_trace.as_ref().unwrap();
            assert!(trace.final_cost <= trace.initial_cost);
            assert_eq!(
                trace.final_cost == trace.initial_cost,
                trace.swaps_committed == 0
            );
            assert!(trace.commits.iter().all(|commit| {
                commit.recomputed_cost_after < commit.cost_before
                    && commit.predicted_cost_after == commit.recomputed_cost_after
            }));
            validate_tour(&matrix, &result.tour).unwrap();
        }
    }

    #[test]
    fn decision_vocabulary_identity_is_registration_order_independent() {
        let forward = decision_operator_descriptors(&CuratedTspKnowledgeSource::new(false));
        let reverse = decision_operator_descriptors(&CuratedTspKnowledgeSource::new(true));
        assert_eq!(
            decision_vocabulary_hash(&forward),
            decision_vocabulary_hash(&reverse)
        );
        assert_eq!(forward.len(), TspDecisionOperator::ALL.len());
        assert!(
            forward
                .iter()
                .filter(|descriptor| descriptor.semantic_contract.requires_metric)
                .all(|descriptor| descriptor.required_representations.len() == 3)
        );
    }
}
#[cfg(test)]
mod codex_l_0033 {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};

    fn matrix(n: u16, upper: Vec<u64>) -> SymmetricDistanceMatrix {
        SymmetricDistanceMatrix {
            city_count: n,
            upper_triangle: upper.into_boxed_slice(),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "l0033-f02")),
        }
    }

    #[test]
    fn cheapest_insertion_ranks_first_remaining_city() {
        let input = matrix(5, vec![5, 6, 5, 5, 10, 9, 8, 6, 8, 5]);
        assert!(crate::loomlab::tsp::is_finite_metric(&input));
        let (tour, work) = insertion(&input, false).unwrap();
        assert_eq!(tour, [0, 2, 3, 4, 1]);
        assert_eq!(crate::loomlab::tsp::tour_cost(&input, &tour).unwrap(), 30);
        assert_eq!(insertion(&input, false).unwrap(), (tour, work));
        assert_eq!(insertion(&matrix(2, vec![7]), false).unwrap().0, [0, 1]);
        assert_eq!(
            insertion(&matrix(4, vec![1; 6]), false).unwrap().0,
            [0, 3, 2, 1]
        );
        assert_eq!(
            insertion(&matrix(3, vec![u64::MAX; 3]), false),
            Err(ExactTspError::CostOverflow)
        );
    }
}

#[cfg(test)]
mod versioned_tests;
