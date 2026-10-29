use crate::loomlab::error::RepresentationError;
use crate::loomlab::fingerprint::{StableArtifactHash, StableProblemHash, StableWitnessHash};
use crate::loomlab::representation::*;
use crate::loomlab::tsp::catalog::*;
use crate::loomlab::tsp::corpus::TspGenerationParameters;
use serde::Serialize;
use std::collections::{BTreeSet, VecDeque};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct RepresentationSearchBudget {
    pub max_views: usize,
    pub max_edges: usize,
    pub max_adapter_executions: usize,
    pub max_depth: usize,
    pub optional_elapsed_limit: Option<Duration>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AcquisitionTrace {
    pub adapter: String,
    pub source_schema: String,
    pub target_schema: Option<String>,
    pub published: bool,
}

pub struct RepresentationSearchResult {
    pub graph: RepresentationGraph,
    pub artifacts: TspArtifactStore,
    pub stop_reason: RepresentationSearchStopReason,
    pub adapter_executions: usize,
    pub acquisition_traces: Vec<AcquisitionTrace>,
}

#[derive(Clone, Debug)]
pub struct DeterministicTspInstance {
    pub matrix: SymmetricDistanceMatrix,
    pub rectilinear_points: Option<RectilinearPointConfiguration>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TspInstanceFamily {
    Rectilinear,
    ClusteredRectilinear,
    WeightedTreeMetric,
    NearTreeMetric,
    GeneralFiniteMetric,
}

impl TspInstanceFamily {
    pub const ALL: [Self; 5] = [
        Self::Rectilinear,
        Self::ClusteredRectilinear,
        Self::WeightedTreeMetric,
        Self::NearTreeMetric,
        Self::GeneralFiniteMetric,
    ];
}

// SOURCE: All constructor parameters are u16. With at most20 vertices, L1
// coordinates stay below2^33 and positive shortest paths below20*u16::MAX
// (the weighted-tree branch explicitly caps each edge at10000).
pub const MAX_DETERMINISTIC_TSP_CITIES: usize = 20;

fn validate_generated_city_count(city_count: usize) {
    assert!((6..=MAX_DETERMINISTIC_TSP_CITIES).contains(&city_count));
    let entries = city_count
        .checked_mul(city_count)
        .expect("bounded table count");
    std::alloc::Layout::array::<u64>(entries).expect("bounded table allocation");
    u16::try_from(city_count).expect("bounded city identity");
}

impl DeterministicTspInstance {
    pub fn for_parameters(
        seed: u64,
        city_count: usize,
        parameters: &TspGenerationParameters,
    ) -> Self {
        match parameters {
            TspGenerationParameters::Rectilinear {
                aspect_x,
                aspect_y,
                coordinate_dispersion,
                collinear_period,
                hull_bias,
            } => Self::rectilinear_with_parameters(
                seed,
                city_count,
                *aspect_x,
                *aspect_y,
                *coordinate_dispersion,
                *collinear_period,
                *hull_bias,
            ),
            TspGenerationParameters::ClusteredRectilinear {
                cluster_count,
                intra_cluster_radius,
                inter_cluster_separation,
                cluster_size_imbalance,
            } => Self::clustered_rectilinear_with_parameters(
                seed,
                city_count,
                *cluster_count,
                *intra_cluster_radius,
                *inter_cluster_separation,
                *cluster_size_imbalance,
            ),
            TspGenerationParameters::WeightedTreeMetric {
                maximum_degree,
                branch_depth_bias,
                edge_weight_dispersion,
                star_bias,
            } => Self::weighted_tree_with_parameters(
                seed,
                city_count,
                *maximum_degree,
                *branch_depth_bias,
                *edge_weight_dispersion,
                *star_bias,
            ),
            TspGenerationParameters::NearTreeMetric {
                maximum_degree,
                added_non_tree_edges,
                shortcut_weight_bound,
                preserve_hub,
            } => Self::near_tree_with_parameters(
                seed,
                city_count,
                *maximum_degree,
                *added_non_tree_edges,
                *shortcut_weight_bound,
                *preserve_hub,
            ),
            TspGenerationParameters::GeneralFiniteMetric {
                source_density_numerator,
                source_density_denominator,
                edge_weight_dispersion,
                degeneracy_modulus,
                symmetric,
            } => Self::general_finite_with_parameters(
                seed,
                city_count,
                *source_density_numerator,
                *source_density_denominator,
                *edge_weight_dispersion,
                *degeneracy_modulus,
                *symmetric,
            ),
        }
    }

    pub fn for_family(family: TspInstanceFamily, seed: u64, city_count: usize) -> Self {
        match family {
            TspInstanceFamily::Rectilinear => Self::rectilinear(seed, city_count),
            TspInstanceFamily::ClusteredRectilinear => {
                Self::clustered_rectilinear(seed, city_count)
            }
            TspInstanceFamily::WeightedTreeMetric => Self::weighted_tree_metric(seed, city_count),
            TspInstanceFamily::NearTreeMetric => Self::near_tree_metric(seed, city_count),
            TspInstanceFamily::GeneralFiniteMetric => Self::general_finite_metric(seed, city_count),
        }
    }

    pub fn rectilinear(seed: u64, city_count: usize) -> Self {
        let parameters = TspGenerationParameters::for_variant(TspInstanceFamily::Rectilinear, 0);
        Self::for_parameters(seed, city_count, &parameters)
    }

    fn rectilinear_with_parameters(
        seed: u64,
        city_count: usize,
        aspect_x: u16,
        aspect_y: u16,
        coordinate_dispersion: u16,
        collinear_period: u16,
        hull_bias: u16,
    ) -> Self {
        validate_generated_city_count(city_count);
        let mut state = seed;
        let mut points = Vec::new();
        let mut occupied = BTreeSet::new();
        for index in 0..city_count {
            let dispersion = u64::from(coordinate_dispersion.max(1));
            let hull = if hull_bias != 0 && index % 2 == 0 {
                i64::from(hull_bias) * index as i64
            } else {
                0
            };
            let x = next_bounded(&mut state, dispersion) as i64 * i64::from(aspect_x) + hull;
            let mut y = if collinear_period != 0 && index % usize::from(collinear_period) == 0 {
                i64::from(aspect_y) * 3
            } else {
                next_bounded(&mut state, dispersion) as i64 * i64::from(aspect_y) + index as i64
            };
            while !occupied.insert((x, y)) {
                y += 1;
            }
            points.push(RectilinearPoint { x, y });
        }
        Self::from_rectilinear_points(points)
    }

    pub fn clustered_rectilinear(seed: u64, city_count: usize) -> Self {
        let parameters =
            TspGenerationParameters::for_variant(TspInstanceFamily::ClusteredRectilinear, 0);
        Self::for_parameters(seed, city_count, &parameters)
    }

    fn clustered_rectilinear_with_parameters(
        seed: u64,
        city_count: usize,
        cluster_count: u16,
        intra_cluster_radius: u16,
        inter_cluster_separation: u16,
        cluster_size_imbalance: u16,
    ) -> Self {
        validate_generated_city_count(city_count);
        let mut state = seed;
        let mut points = Vec::with_capacity(city_count);
        let mut occupied = BTreeSet::new();
        for index in 0..city_count {
            let biased = index + usize::from(cluster_size_imbalance) * (index % 2);
            let cluster = biased % usize::from(cluster_count.max(1));
            let separation = i64::from(inter_cluster_separation);
            let radius = u64::from(intra_cluster_radius.max(1));
            let x = cluster as i64 * separation + next_bounded(&mut state, radius) as i64;
            let mut y =
                cluster as i64 * (separation / 2 + 1) + next_bounded(&mut state, radius) as i64;
            while !occupied.insert((x, y)) {
                y += 1;
            }
            points.push(RectilinearPoint { x, y });
        }
        Self::from_rectilinear_points(points)
    }

    pub fn weighted_tree_metric(seed: u64, city_count: usize) -> Self {
        let parameters =
            TspGenerationParameters::for_variant(TspInstanceFamily::WeightedTreeMetric, 0);
        Self::for_parameters(seed, city_count, &parameters)
    }

    fn weighted_tree_with_parameters(
        seed: u64,
        city_count: usize,
        maximum_degree: u16,
        branch_depth_bias: u16,
        edge_weight_dispersion: u16,
        star_bias: u16,
    ) -> Self {
        validate_generated_city_count(city_count);
        let mut state = seed;
        let mut edges = Vec::with_capacity(city_count - 1);
        for city in 1..city_count {
            let degree = usize::from(maximum_degree.max(1));
            let balanced_parent = (city - 1) / degree;
            let path_parent = city - 1;
            let random_parent = next_bounded(&mut state, city as u64) as usize;
            let parent = if star_bias >= 8 {
                0
            } else if branch_depth_bias >= 7 {
                path_parent
            } else if branch_depth_bias <= 2 {
                balanced_parent
            } else {
                random_parent.min(city - 1)
            };
            let raw = 1 + next_bounded(&mut state, u64::from(edge_weight_dispersion.max(1)));
            let weight = if edge_weight_dispersion > 100 {
                raw.saturating_mul(raw).min(10_000)
            } else {
                raw
            };
            edges.push((parent, city, weight));
        }
        Self::from_shortest_path_edges(city_count, &edges)
    }

    pub fn near_tree_metric(seed: u64, city_count: usize) -> Self {
        let parameters = TspGenerationParameters::for_variant(TspInstanceFamily::NearTreeMetric, 0);
        Self::for_parameters(seed, city_count, &parameters)
    }

    fn near_tree_with_parameters(
        seed: u64,
        city_count: usize,
        maximum_degree: u16,
        added_non_tree_edges: u16,
        shortcut_weight_bound: u16,
        preserve_hub: bool,
    ) -> Self {
        validate_generated_city_count(city_count);
        let mut state = seed;
        let mut edges = Vec::with_capacity(
            city_count
                .checked_add(usize::from(added_non_tree_edges))
                .expect("bounded edge count"),
        );
        for city in 1..city_count {
            let parent = if preserve_hub && city <= usize::from(maximum_degree) {
                0
            } else if maximum_degree <= 2 {
                city - 1
            } else {
                next_bounded(&mut state, city as u64) as usize
            };
            let weight = 3 + next_bounded(&mut state, 89);
            edges.push((parent, city, weight));
        }
        for _ in 0..added_non_tree_edges {
            let left = next_bounded(&mut state, city_count as u64) as usize;
            let mut right = next_bounded(&mut state, city_count as u64) as usize;
            if right == left {
                right = (right + 1) % city_count;
            }
            edges.push((
                left,
                right,
                1 + next_bounded(&mut state, u64::from(shortcut_weight_bound.max(1))),
            ));
        }
        Self::from_shortest_path_edges(city_count, &edges)
    }

    pub fn general_finite_metric(seed: u64, city_count: usize) -> Self {
        let parameters =
            TspGenerationParameters::for_variant(TspInstanceFamily::GeneralFiniteMetric, 0);
        Self::for_parameters(seed, city_count, &parameters)
    }

    #[allow(clippy::too_many_arguments)]
    fn general_finite_with_parameters(
        seed: u64,
        city_count: usize,
        source_density_numerator: u16,
        source_density_denominator: u16,
        edge_weight_dispersion: u16,
        degeneracy_modulus: u16,
        symmetric: bool,
    ) -> Self {
        validate_generated_city_count(city_count);
        assert!(symmetric, "the initial TSP substrate is symmetric");
        let mut state = seed;
        let mut edges = Vec::new();
        for city in 0..city_count {
            edges.push((
                city,
                (city + 1) % city_count,
                1 + next_bounded(&mut state, u64::from(edge_weight_dispersion.max(1))),
            ));
        }
        for left in 0..city_count {
            for right in (left + 2)..city_count {
                if (left + 1) % city_count == right || (right + 1) % city_count == left {
                    continue;
                }
                let numerator = u64::from(source_density_numerator);
                let denominator = u64::from(source_density_denominator.max(1));
                if next_bounded(&mut state, denominator) < numerator {
                    let raw =
                        1 + next_bounded(&mut state, u64::from(edge_weight_dispersion.max(1)));
                    let weight = if degeneracy_modulus > 1 {
                        1 + raw % u64::from(degeneracy_modulus)
                    } else {
                        raw
                    };
                    edges.push((left, right, weight));
                }
            }
        }
        Self::from_shortest_path_edges(city_count, &edges)
    }

    fn from_rectilinear_points(points: Vec<RectilinearPoint>) -> Self {
        let points = RectilinearPointConfiguration {
            content_hash: hash_points(&points),
            points: points.into_boxed_slice(),
        };
        let matrix = matrix_from_rectilinear_points(&points).expect("bounded L1 instance");
        Self {
            matrix,
            rectilinear_points: Some(points),
        }
    }

    fn from_shortest_path_edges(city_count: usize, edges: &[(usize, usize, u64)]) -> Self {
        const INF: u64 = u64::MAX / 4;
        let mut distances = vec![vec![INF; city_count]; city_count];
        for (city, row) in distances.iter_mut().enumerate() {
            row[city] = 0;
        }
        for &(left, right, weight) in edges {
            distances[left][right] = distances[left][right].min(weight);
            distances[right][left] = distances[right][left].min(weight);
        }
        for via in 0..city_count {
            for left in 0..city_count {
                for right in 0..city_count {
                    let candidate = distances[left][via]
                        .checked_add(distances[via][right])
                        .unwrap_or(INF);
                    distances[left][right] = distances[left][right].min(candidate);
                }
            }
        }
        let mut upper_triangle = Vec::with_capacity(
            city_count
                .checked_mul(city_count - 1)
                .expect("bounded upper-triangle count")
                / 2,
        );
        for (left, row) in distances.iter().enumerate() {
            for &distance in row.iter().skip(left + 1) {
                assert!(
                    distance < INF,
                    "deterministic generator must remain connected"
                );
                upper_triangle.push(distance);
            }
        }
        Self::from_upper_triangle(city_count as u16, upper_triangle)
    }

    pub fn from_upper_triangle(city_count: u16, upper_triangle: Vec<u64>) -> Self {
        let content_hash = hash_matrix(city_count, &upper_triangle);
        Self {
            matrix: SymmetricDistanceMatrix {
                city_count,
                upper_triangle: upper_triangle.into_boxed_slice(),
                content_hash,
            },
            rectilinear_points: None,
        }
    }
}

fn next_bounded(state: &mut u64, upper: u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 24) % upper
}

/// Implements `impl:LAB-TSP-SRE`.
pub fn construct_tsp_representation_graph(
    instance: DeterministicTspInstance,
    knowledge: &CuratedTspKnowledgeSource,
    budget: RepresentationSearchBudget,
) -> Result<RepresentationSearchResult, RepresentationError> {
    let mut store = TspArtifactStore::default();
    let points_id = instance
        .rectilinear_points
        .map(|points| store.rectilinear_points.push(points));
    let matrix_hash = instance.matrix.content_hash;
    let city_count = instance.matrix.city_count;
    let matrix_id = store.distance_matrices.push(instance.matrix);
    let mut problem_writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.problem");
    matrix_hash.0.write_canonical(&mut problem_writer);
    let problem_hash = StableProblemHash(problem_writer.finish());
    let problem_artifact_hash = StableArtifactHash(problem_hash.0);
    let problem_id = store.problems.push(TspProblemArtifact {
        city_count,
        distance_matrix: matrix_id,
        rectilinear_points: points_id,
        content_hash: problem_artifact_hash,
    });
    let descriptor = OptimizationProblemDescriptor {
        family: knowledge.family,
        family_fingerprint: knowledge.family_fingerprint,
        instance_hash: problem_hash,
        instance_schema: knowledge.schemas.problem,
        instance_schema_fingerprint: knowledge.schema_fingerprint(knowledge.schemas.problem),
        feasible_solution_schema: knowledge.schemas.tour_space,
        feasible_solution_schema_fingerprint: knowledge
            .schema_fingerprint(knowledge.schemas.tour_space),
        objective: ObjectiveDefinition::MinimizeTourCost,
    };
    let mut graph = RepresentationGraph::new(descriptor);
    let root_admission = RepresentationAdmission::Admitted {
        evidence: RepresentationEvidence::ConstructionChecked,
    };
    let root_hash = RepresentationInstance::canonical_hash(
        knowledge.schema_fingerprint(knowledge.schemas.problem),
        problem_artifact_hash,
        &root_admission,
    );
    let graph_budget = RepresentationGraphBudget {
        max_views: budget.max_views,
        max_edges: budget.max_edges,
    };
    let (root, _) = graph
        .insert_view(
            RepresentationInstance {
                schema: knowledge.schemas.problem,
                schema_fingerprint: knowledge.schema_fingerprint(knowledge.schemas.problem),
                artifact: RepresentationArtifactRef::TspProblem(problem_id),
                artifact_hash: problem_artifact_hash,
                stable_hash: root_hash,
                admission: root_admission,
                provenance: RepresentationProvenance::root(),
            },
            graph_budget,
        )
        .map_err(|_| RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::ProblemToDistanceMatrix.stable_fingerprint(),
            reason: "root view exceeds budget".into(),
        })?;

    let started = Instant::now();
    let mut queue = VecDeque::from([(root, 0_usize)]);
    let mut executed = BTreeSet::new();
    let mut executions = 0_usize;
    let mut traces = Vec::new();
    let mut stop = RepresentationSearchStopReason::CatalogFixpointReached;
    while let Some((source_id, depth)) = queue.pop_front() {
        if depth >= budget.max_depth {
            if !knowledge
                .outgoing_adapters(graph.views[source_id].schema)
                .is_empty()
            {
                stop = RepresentationSearchStopReason::DepthBudgetReached;
            }
            continue;
        }
        let mut adapters = knowledge
            .outgoing_adapters(graph.views[source_id].schema)
            .to_vec();
        adapters.sort_unstable_by_key(|adapter| adapter.stable_fingerprint());
        for adapter in adapters {
            if executions >= budget.max_adapter_executions {
                stop = RepresentationSearchStopReason::AdapterExecutionBudgetReached;
                break;
            }
            if budget
                .optional_elapsed_limit
                .is_some_and(|limit| started.elapsed() >= limit)
            {
                stop = RepresentationSearchStopReason::ElapsedLimitReached;
                break;
            }
            let source_hash = graph.views[source_id].stable_hash;
            if !executed.insert((source_hash, adapter.stable_fingerprint())) {
                continue;
            }
            executions += 1;
            let source_schema = graph.views[source_id].schema;
            let source_artifact = graph.views[source_id].artifact;
            let source_schema_name = knowledge.catalog.schemas[source_schema].name.clone();
            let store_before = store.clone();
            let counts = artifact_counts(&store_before);
            let output = execute_curated_adapter(
                adapter,
                &knowledge.catalog.schemas[source_schema],
                source_artifact,
                &mut store,
                knowledge,
            )?;
            let Some(output) = output else {
                debug_assert_eq!(artifact_counts(&store), counts);
                traces.push(AcquisitionTrace {
                    adapter: adapter.name().into(),
                    source_schema: source_schema_name,
                    target_schema: None,
                    published: false,
                });
                continue;
            };
            if graph.views.len() >= budget.max_views {
                stop = RepresentationSearchStopReason::ViewBudgetReached;
                store = store_before;
                break;
            }
            if graph.edges.len() >= budget.max_edges {
                stop = RepresentationSearchStopReason::EdgeBudgetReached;
                store = store_before;
                break;
            }
            let target_schema = &knowledge.catalog.schemas[output.target_schema];
            validate_schema_artifact_kind(target_schema, output.artifact)?;
            let stable_hash = RepresentationInstance::canonical_hash(
                target_schema.stable_id,
                output.artifact_hash,
                &output.admission,
            );
            let provenance = RepresentationProvenance {
                adapter: Some(knowledge.adapter_id(adapter)),
                adapter_fingerprint: Some(adapter.stable_fingerprint()),
                parents: Box::new([source_hash]),
                inputs: Box::new([ProvenanceInput {
                    kind: ProvenanceInputKind::CatalogDeclaration,
                    fingerprint: StableWitnessHash(adapter.stable_fingerprint().0),
                }]),
            };
            let (target_id, inserted) = graph
                .insert_view(
                    RepresentationInstance {
                        schema: output.target_schema,
                        schema_fingerprint: target_schema.stable_id,
                        artifact: output.artifact,
                        artifact_hash: output.artifact_hash,
                        stable_hash,
                        admission: output.admission,
                        provenance,
                    },
                    graph_budget,
                )
                .map_err(|_| RepresentationError::AdapterValidation {
                    adapter: adapter.stable_fingerprint(),
                    reason: "view budget reached".into(),
                })?;
            let edge = RepresentationEdge {
                source: source_id,
                target: target_id,
                source_hash,
                target_hash: graph.views[target_id].stable_hash,
                adapter: knowledge.adapter_id(adapter),
                adapter_fingerprint: adapter.stable_fingerprint(),
                relation: output.relation,
                witness: output.witness,
            };
            graph.insert_edge(edge, graph_budget)?;
            traces.push(AcquisitionTrace {
                adapter: adapter.name().into(),
                source_schema: source_schema_name,
                target_schema: Some(target_schema.name.clone()),
                published: true,
            });
            if inserted {
                queue.push_back((target_id, depth + 1));
            } else {
                store = store_before;
            }
        }
        if stop != RepresentationSearchStopReason::CatalogFixpointReached {
            break;
        }
    }
    graph.validate()?;
    Ok(RepresentationSearchResult {
        graph,
        artifacts: store,
        stop_reason: stop,
        adapter_executions: executions,
        acquisition_traces: traces,
    })
}

/// Implements `impl:LAB-TSP-SRE-VALIDATOR`.
pub fn validate_tsp_representation_result(
    result: &RepresentationSearchResult,
    knowledge: &CuratedTspKnowledgeSource,
) -> Result<(), RepresentationError> {
    result.graph.validate()?;
    for view in result.graph.views.values() {
        let schema = knowledge
            .schema(view.schema)
            .ok_or(RepresentationError::MissingEndpoint)?;
        validate_schema_artifact_kind(schema, view.artifact)?;
        if result.artifacts.artifact_hash(view.artifact) != Some(view.artifact_hash) {
            return Err(RepresentationError::InvalidStableFingerprint);
        }
    }
    Ok(())
}

fn artifact_counts(store: &TspArtifactStore) -> [usize; 6] {
    [
        store.problems.len(),
        store.distance_matrices.len(),
        store.weighted_graphs.len(),
        store.rectilinear_points.len(),
        store.minimum_spanning_trees.len(),
        store.tour_spaces.len(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> RepresentationSearchBudget {
        RepresentationSearchBudget {
            max_views: 16,
            max_edges: 24,
            max_adapter_executions: 32,
            max_depth: 6,
            optional_elapsed_limit: None,
        }
    }

    #[test]
    fn curated_tsp_graph_is_deterministic_and_carries_distinct_shared_metric_view() {
        let instance = DeterministicTspInstance::rectilinear(7, 8);
        let forward = construct_tsp_representation_graph(
            instance.clone(),
            &CuratedTspKnowledgeSource::new(false),
            budget(),
        )
        .unwrap();
        let reverse = construct_tsp_representation_graph(
            instance,
            &CuratedTspKnowledgeSource::new(true),
            budget(),
        )
        .unwrap();
        assert_eq!(forward.graph.stable_hash(), reverse.graph.stable_hash());
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let matrix = forward
            .graph
            .views
            .values()
            .find(|view| {
                view.schema_fingerprint == knowledge.schema_fingerprint(knowledge.schemas.matrix)
            })
            .unwrap();
        let metric = forward
            .graph
            .views
            .values()
            .find(|view| {
                view.schema_fingerprint == knowledge.schema_fingerprint(knowledge.schemas.metric)
            })
            .unwrap();
        assert_eq!(matrix.artifact_hash, metric.artifact_hash);
        assert_ne!(matrix.stable_hash, metric.stable_hash);
    }

    #[test]
    fn matrix_graph_round_trip_and_rectilinear_l1_are_exact() {
        let instance = DeterministicTspInstance::rectilinear(11, 6);
        let matrix = instance.matrix.clone();
        let graph = graph_from_matrix(&matrix);
        let round_trip = matrix_from_graph(&graph).unwrap();
        assert_eq!(matrix.upper_triangle, round_trip.upper_triangle);
        assert_eq!(matrix.content_hash, round_trip.content_hash);
        assert_eq!(
            matrix_distance(&matrix, 0, 1),
            matrix_distance(&round_trip, 0, 1)
        );
    }

    #[test]
    fn metric_enrichment_rejects_triangle_violation_without_publication() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let instance = DeterministicTspInstance::from_upper_triangle(3, vec![1, 9, 1]);
        assert!(!is_finite_metric(&instance.matrix));
        let result = construct_tsp_representation_graph(instance, &knowledge, budget()).unwrap();
        assert!(
            result
                .graph
                .views
                .values()
                .all(|view| view.schema_fingerprint
                    != knowledge.schema_fingerprint(knowledge.schemas.metric))
        );
    }

    #[test]
    fn metric_enrichment_rejects_zero_distance_between_distinct_points() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let instance = DeterministicTspInstance::from_upper_triangle(3, vec![0, 1, 1]);
        assert!(!is_finite_metric(&instance.matrix));
        let result = construct_tsp_representation_graph(instance, &knowledge, budget()).unwrap();
        assert!(
            result
                .graph
                .views
                .values()
                .all(|view| view.schema_fingerprint
                    != knowledge.schema_fingerprint(knowledge.schemas.metric))
        );
    }

    #[test]
    fn mst_is_derived_and_names_forgotten_tsp_constraints() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let result = construct_tsp_representation_graph(
            DeterministicTspInstance::rectilinear(3, 7),
            &knowledge,
            budget(),
        )
        .unwrap();
        let edge = result
            .graph
            .edges
            .values()
            .find(|edge| {
                result.graph.views[edge.target].schema_fingerprint
                    == knowledge.schema_fingerprint(knowledge.schemas.mst)
            })
            .unwrap();
        let RepresentationRelation::DerivedView {
            forgotten_constraints,
            ..
        } = &edge.relation
        else {
            panic!("MST must remain derived")
        };
        assert_eq!(forgotten_constraints.len(), 3);
        assert!(
            forgotten_constraints
                .iter()
                .any(|(_, name)| name == "single-cycle-feasibility")
        );
    }

    #[test]
    fn tour_space_is_not_an_instance_isomorphism() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let result = construct_tsp_representation_graph(
            DeterministicTspInstance::rectilinear(4, 6),
            &knowledge,
            budget(),
        )
        .unwrap();
        let edge = result
            .graph
            .edges
            .values()
            .find(|edge| {
                result.graph.views[edge.target].schema_fingerprint
                    == knowledge.schema_fingerprint(knowledge.schemas.tour_space)
            })
            .unwrap();
        assert!(matches!(
            edge.relation,
            RepresentationRelation::SolutionSpaceView { .. }
        ));
    }

    #[test]
    fn depth_and_view_limits_return_valid_partial_graphs() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let limited = RepresentationSearchBudget {
            max_views: 2,
            max_edges: 8,
            max_adapter_executions: 8,
            max_depth: 1,
            optional_elapsed_limit: None,
        };
        let result = construct_tsp_representation_graph(
            DeterministicTspInstance::rectilinear(5, 6),
            &knowledge,
            limited,
        )
        .unwrap();
        assert!(matches!(
            result.stop_reason,
            RepresentationSearchStopReason::ViewBudgetReached
                | RepresentationSearchStopReason::DepthBudgetReached
        ));
        result.graph.validate().unwrap();
    }

    #[test]
    fn typed_adapter_mismatch_fails_before_mutating_store() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let mut store = TspArtifactStore::default();
        let points = vec![
            RectilinearPoint { x: 0, y: 0 },
            RectilinearPoint { x: 1, y: 1 },
        ];
        let id = store
            .rectilinear_points
            .push(RectilinearPointConfiguration {
                content_hash: hash_points(&points),
                points: points.into_boxed_slice(),
            });
        let before = artifact_counts(&store);
        assert!(
            execute_curated_adapter(
                CuratedTspAdapter::WeightedGraphToMst,
                &knowledge.catalog.schemas[knowledge.schemas.graph],
                RepresentationArtifactRef::RectilinearPoints(id),
                &mut store,
                &knowledge
            )
            .is_err()
        );
        assert_eq!(artifact_counts(&store), before);
    }
}
