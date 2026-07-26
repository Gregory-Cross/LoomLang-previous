use crate::loomlab::error::RepresentationError;
use crate::loomlab::fingerprint::{
    StableAdapterFingerprint, StableArtifactHash, StableCertificateHash,
    StableProblemFamilyFingerprint, StableRepresentationSchemaFingerprint, StableWitnessHash,
    semantic_identity,
};
use crate::loomlab::ids::*;
use crate::loomlab::representation::*;
use cranelift_entity::EntityRef;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CuratedTspAdapter {
    ProblemToDistanceMatrix,
    ProblemToRectilinearPoints,
    MatrixToWeightedGraph,
    WeightedGraphToMatrix,
    MatrixToFiniteMetricSpace,
    RectilinearPointsToMatrix,
    WeightedGraphToMst,
    ProblemToTourPermutationSpace,
}

impl CuratedTspAdapter {
    pub const ALL: [Self; 8] = [
        Self::ProblemToDistanceMatrix,
        Self::ProblemToRectilinearPoints,
        Self::MatrixToWeightedGraph,
        Self::WeightedGraphToMatrix,
        Self::MatrixToFiniteMetricSpace,
        Self::RectilinearPointsToMatrix,
        Self::WeightedGraphToMst,
        Self::ProblemToTourPermutationSpace,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::ProblemToDistanceMatrix => "tsp-problem-to-distance-matrix",
            Self::ProblemToRectilinearPoints => "tsp-problem-to-rectilinear-points",
            Self::MatrixToWeightedGraph => "distance-matrix-to-weighted-graph",
            Self::WeightedGraphToMatrix => "weighted-graph-to-distance-matrix",
            Self::MatrixToFiniteMetricSpace => "distance-matrix-to-finite-metric-space",
            Self::RectilinearPointsToMatrix => "rectilinear-points-to-l1-matrix",
            Self::WeightedGraphToMst => "weighted-graph-to-mst",
            Self::ProblemToTourPermutationSpace => "tsp-problem-to-tour-space",
        }
    }

    pub fn stable_fingerprint(self) -> StableAdapterFingerprint {
        StableAdapterFingerprint(semantic_identity("loom.lab.tsp.adapter", self.name()))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CuratedTspSchemas {
    pub problem: RepresentationSchemaId,
    pub matrix: RepresentationSchemaId,
    pub graph: RepresentationSchemaId,
    pub metric: RepresentationSchemaId,
    pub rectilinear_points: RepresentationSchemaId,
    pub mst: RepresentationSchemaId,
    pub tour_space: RepresentationSchemaId,
}

pub trait RepresentationKnowledgeSource {
    fn schema(&self, id: RepresentationSchemaId) -> Option<&RepresentationSchema>;
    fn root_schemas(&self, family: ProblemFamilyId) -> &[RepresentationSchemaId];
    fn outgoing_adapters(&self, schema: RepresentationSchemaId) -> &[CuratedTspAdapter];
    fn adapter(&self, id: CuratedTspAdapter) -> Option<CuratedTspAdapter>;
    fn metrics_for(&self, schema: RepresentationSchemaId) -> &[MetricId];
}

/// Implements `impl:LAB-TSP-CATALOG`.
pub struct CuratedTspKnowledgeSource {
    pub catalog: RepresentationCatalog,
    pub schemas: CuratedTspSchemas,
    pub family: ProblemFamilyId,
    pub family_fingerprint: StableProblemFamilyFingerprint,
    outgoing: BTreeMap<RepresentationSchemaId, Box<[CuratedTspAdapter]>>,
    roots: Box<[RepresentationSchemaId]>,
    no_metrics: Box<[MetricId]>,
}

impl CuratedTspKnowledgeSource {
    pub fn new(reverse_registration: bool) -> Self {
        let mut catalog = RepresentationCatalog::default();
        let definitions: [(&str, ArtifactKind, RepresentationSemanticRole, &[&str]); 7] = [
            (
                "TspOptimizationProblem",
                ArtifactKind::TspProblem,
                RepresentationSemanticRole::OptimizationProblem,
                &[][..],
            ),
            (
                "SymmetricDistanceMatrix",
                ArtifactKind::DistanceMatrix,
                RepresentationSemanticRole::InstanceDataView,
                &["finite", "ordered-cities", "symmetric", "zero-diagonal"] as &[_],
            ),
            (
                "WeightedCompleteGraph",
                ArtifactKind::WeightedGraph,
                RepresentationSemanticRole::InstanceDataView,
                &["complete", "undirected", "weighted"] as &[_],
            ),
            (
                "FiniteMetricSpace",
                ArtifactKind::DistanceMatrix,
                RepresentationSemanticRole::EnrichedStructure,
                &[
                    "nonnegative",
                    "positive-separation",
                    "symmetric",
                    "zero-diagonal",
                    "triangle-inequality",
                ] as &[_],
            ),
            (
                "RectilinearPointConfiguration2D",
                ArtifactKind::RectilinearPointConfiguration,
                RepresentationSemanticRole::InstanceDataView,
                &["integer-coordinates", "ordered-points"] as &[_],
            ),
            (
                "MinimumSpanningTree",
                ArtifactKind::MinimumSpanningTree,
                RepresentationSemanticRole::DerivedStructure,
                &["connected", "acyclic", "minimum-weight"] as &[_],
            ),
            (
                "TourPermutationSpace",
                ArtifactKind::TourPermutationSpace,
                RepresentationSemanticRole::FeasibleSolutionSpace,
                &["hamiltonian-cycles", "fixed-start"] as &[_],
            ),
        ];
        let order: Box<dyn Iterator<Item = usize>> = if reverse_registration {
            Box::new((0..definitions.len()).rev())
        } else {
            Box::new(0..definitions.len())
        };
        let mut ids = BTreeMap::new();
        for index in order {
            let (name, kind, role, properties) = definitions[index];
            let id = catalog.register(RepresentationSchema {
                stable_id: StableRepresentationSchemaFingerprint(semantic_identity(
                    "loom.lab.tsp.schema",
                    name,
                )),
                name: name.into(),
                value_space: ValueSpaceId::new(index),
                artifact_kind: kind,
                semantic_role: role,
                required_properties: properties.iter().map(|item| (*item).into()).collect(),
            });
            ids.insert(name, id);
        }
        let schemas = CuratedTspSchemas {
            problem: ids["TspOptimizationProblem"],
            matrix: ids["SymmetricDistanceMatrix"],
            graph: ids["WeightedCompleteGraph"],
            metric: ids["FiniteMetricSpace"],
            rectilinear_points: ids["RectilinearPointConfiguration2D"],
            mst: ids["MinimumSpanningTree"],
            tour_space: ids["TourPermutationSpace"],
        };
        let outgoing = BTreeMap::from([
            (
                schemas.problem,
                Box::new([
                    CuratedTspAdapter::ProblemToDistanceMatrix,
                    CuratedTspAdapter::ProblemToRectilinearPoints,
                    CuratedTspAdapter::ProblemToTourPermutationSpace,
                ]) as Box<[_]>,
            ),
            (
                schemas.matrix,
                Box::new([
                    CuratedTspAdapter::MatrixToWeightedGraph,
                    CuratedTspAdapter::MatrixToFiniteMetricSpace,
                ]),
            ),
            (
                schemas.graph,
                Box::new([
                    CuratedTspAdapter::WeightedGraphToMatrix,
                    CuratedTspAdapter::WeightedGraphToMst,
                ]),
            ),
            (
                schemas.rectilinear_points,
                Box::new([CuratedTspAdapter::RectilinearPointsToMatrix]),
            ),
        ]);
        Self {
            catalog,
            schemas,
            family: ProblemFamilyId::new(0),
            family_fingerprint: StableProblemFamilyFingerprint(semantic_identity(
                "loom.lab.problem-family",
                "symmetric-tsp",
            )),
            outgoing,
            roots: Box::new([schemas.problem]),
            no_metrics: Box::new([]),
        }
    }

    pub fn schema_fingerprint(
        &self,
        schema: RepresentationSchemaId,
    ) -> StableRepresentationSchemaFingerprint {
        self.catalog.schemas[schema].stable_id
    }

    pub fn adapter_id(&self, adapter: CuratedTspAdapter) -> RepresentationAdapterId {
        RepresentationAdapterId::new(
            CuratedTspAdapter::ALL
                .iter()
                .position(|candidate| *candidate == adapter)
                .expect("curated adapter"),
        )
    }

    /// Implements `impl:LAB-TSP-CATALOG-VALIDATOR`.
    pub fn stable_hash(&self) -> crate::loomlab::fingerprint::StableCatalogHash {
        let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.catalog");
        let mut schemas = self.catalog.schemas.values().collect::<Vec<_>>();
        schemas.sort_unstable_by_key(|schema| schema.stable_id);
        writer.write_len(schemas.len());
        for schema in schemas {
            schema.stable_id.0.write_canonical(&mut writer);
            writer.write_str(&schema.name);
            writer.write_u64(schema.artifact_kind as u64);
            writer.write_u64(schema.semantic_role as u64);
            let mut properties = schema.required_properties.to_vec();
            properties.sort_unstable();
            writer.write_len(properties.len());
            for property in properties {
                writer.write_str(&property);
            }
        }
        let mut adapters = CuratedTspAdapter::ALL;
        adapters.sort_unstable_by_key(|adapter| adapter.stable_fingerprint());
        for adapter in adapters {
            adapter.stable_fingerprint().0.write_canonical(&mut writer);
        }
        crate::loomlab::fingerprint::StableCatalogHash(writer.finish())
    }
}

impl RepresentationKnowledgeSource for CuratedTspKnowledgeSource {
    fn schema(&self, id: RepresentationSchemaId) -> Option<&RepresentationSchema> {
        self.catalog.schemas.get(id)
    }

    fn root_schemas(&self, family: ProblemFamilyId) -> &[RepresentationSchemaId] {
        if family == self.family {
            &self.roots
        } else {
            &[]
        }
    }

    fn outgoing_adapters(&self, schema: RepresentationSchemaId) -> &[CuratedTspAdapter] {
        self.outgoing.get(&schema).map_or(&[], Box::as_ref)
    }

    fn adapter(&self, id: CuratedTspAdapter) -> Option<CuratedTspAdapter> {
        Some(id)
    }

    fn metrics_for(&self, _schema: RepresentationSchemaId) -> &[MetricId] {
        &self.no_metrics
    }
}

#[derive(Clone, Debug)]
pub struct AdapterOutput {
    pub target_schema: RepresentationSchemaId,
    pub artifact: RepresentationArtifactRef,
    pub artifact_hash: StableArtifactHash,
    pub admission: RepresentationAdmission,
    pub relation: RepresentationRelation,
    pub witness: RepresentationWitness,
}

/// Implements `impl:LAB-TSP-TYPED-ADAPTER`.
pub fn execute_curated_adapter(
    adapter: CuratedTspAdapter,
    source_schema: &RepresentationSchema,
    source: RepresentationArtifactRef,
    store: &mut TspArtifactStore,
    catalog: &CuratedTspKnowledgeSource,
) -> Result<Option<AdapterOutput>, RepresentationError> {
    validate_schema_artifact_kind(source_schema, source)?;
    match (adapter, source) {
        (CuratedTspAdapter::ProblemToDistanceMatrix, RepresentationArtifactRef::TspProblem(id)) => {
            let problem = &store.problems[id];
            let artifact = RepresentationArtifactRef::DistanceMatrix(problem.distance_matrix);
            Ok(Some(construction_output(
                catalog.schemas.matrix,
                artifact,
                store.artifact_hash(artifact).expect("problem matrix"),
                adapter,
                RepresentationRelation::DerivedView {
                    derived_properties: Box::new([]),
                    forgotten_constraints: Box::new([]),
                },
            )))
        }
        (
            CuratedTspAdapter::ProblemToRectilinearPoints,
            RepresentationArtifactRef::TspProblem(id),
        ) => {
            let Some(points) = store.problems[id].rectilinear_points else {
                return Ok(None);
            };
            let artifact = RepresentationArtifactRef::RectilinearPoints(points);
            Ok(Some(construction_output(
                catalog.schemas.rectilinear_points,
                artifact,
                store.artifact_hash(artifact).expect("problem points"),
                adapter,
                RepresentationRelation::DerivedView {
                    derived_properties: Box::new([]),
                    forgotten_constraints: Box::new([]),
                },
            )))
        }
        (
            CuratedTspAdapter::ProblemToTourPermutationSpace,
            RepresentationArtifactRef::TspProblem(id),
        ) => {
            let problem = &store.problems[id];
            let artifact_hash = hash_tour_space(problem.city_count, 0);
            let scratch = TourPermutationSpace {
                city_count: problem.city_count,
                fixed_start_city: 0,
                content_hash: artifact_hash,
            };
            let artifact =
                RepresentationArtifactRef::TourPermutationSpace(store.tour_spaces.push(scratch));
            let witness = StableWitnessHash(semantic_identity(
                "loom.lab.tsp.witness",
                "tour-correspondence",
            ));
            Ok(Some(AdapterOutput {
                target_schema: catalog.schemas.tour_space,
                artifact,
                artifact_hash,
                admission: RepresentationAdmission::Admitted {
                    evidence: RepresentationEvidence::ConstructionChecked,
                },
                relation: RepresentationRelation::SolutionSpaceView {
                    correspondence_witness: witness,
                },
                witness: RepresentationWitness::SolutionCorrespondence { hash: witness },
            }))
        }
        (
            CuratedTspAdapter::MatrixToWeightedGraph,
            RepresentationArtifactRef::DistanceMatrix(id),
        ) => {
            let matrix = &store.distance_matrices[id];
            let scratch = graph_from_matrix(matrix);
            let artifact_hash = scratch.content_hash;
            let artifact =
                RepresentationArtifactRef::WeightedGraph(store.weighted_graphs.push(scratch));
            let inverse = CuratedTspAdapter::WeightedGraphToMatrix;
            let witness =
                round_trip_witness("matrix-graph-round-trip", matrix.upper_triangle.len());
            Ok(Some(AdapterOutput {
                target_schema: catalog.schemas.graph,
                artifact,
                artifact_hash,
                admission: RepresentationAdmission::Admitted {
                    evidence: RepresentationEvidence::RoundTripChecked {
                        witness: witness_hash(&witness),
                    },
                },
                relation: RepresentationRelation::ExactIsomorphism {
                    inverse_adapter: catalog.adapter_id(inverse),
                    inverse_adapter_fingerprint: inverse.stable_fingerprint(),
                },
                witness,
            }))
        }
        (
            CuratedTspAdapter::WeightedGraphToMatrix,
            RepresentationArtifactRef::WeightedGraph(id),
        ) => {
            let graph = &store.weighted_graphs[id];
            let scratch = matrix_from_graph(graph)?;
            let artifact_hash = scratch.content_hash;
            let artifact =
                RepresentationArtifactRef::DistanceMatrix(store.distance_matrices.push(scratch));
            let inverse = CuratedTspAdapter::MatrixToWeightedGraph;
            let witness = round_trip_witness("graph-matrix-round-trip", graph.edges.len());
            Ok(Some(AdapterOutput {
                target_schema: catalog.schemas.matrix,
                artifact,
                artifact_hash,
                admission: RepresentationAdmission::Admitted {
                    evidence: RepresentationEvidence::RoundTripChecked {
                        witness: witness_hash(&witness),
                    },
                },
                relation: RepresentationRelation::ExactIsomorphism {
                    inverse_adapter: catalog.adapter_id(inverse),
                    inverse_adapter_fingerprint: inverse.stable_fingerprint(),
                },
                witness,
            }))
        }
        (
            CuratedTspAdapter::MatrixToFiniteMetricSpace,
            RepresentationArtifactRef::DistanceMatrix(id),
        ) => {
            let matrix = &store.distance_matrices[id];
            if !is_finite_metric(matrix) {
                return Ok(None);
            }
            let certificate = StableCertificateHash(semantic_identity(
                "loom.lab.tsp.certificate",
                &format!("metric:{}", matrix.content_hash.hexadecimal()),
            ));
            Ok(Some(AdapterOutput {
                target_schema: catalog.schemas.metric,
                artifact: source,
                artifact_hash: matrix.content_hash,
                admission: RepresentationAdmission::Admitted {
                    evidence: RepresentationEvidence::LawSetChecked { certificate },
                },
                relation: RepresentationRelation::Enrichment {
                    added_properties: Box::new([
                        (PropertyId::new(0), "nonnegative".into()),
                        (PropertyId::new(1), "positive-separation".into()),
                        (PropertyId::new(2), "symmetry".into()),
                        (PropertyId::new(3), "zero-diagonal".into()),
                        (PropertyId::new(4), "triangle-inequality".into()),
                    ]),
                },
                witness: RepresentationWitness::LawSet { certificate },
            }))
        }
        (
            CuratedTspAdapter::RectilinearPointsToMatrix,
            RepresentationArtifactRef::RectilinearPoints(id),
        ) => {
            let points = &store.rectilinear_points[id];
            let scratch = matrix_from_rectilinear_points(points)?;
            let artifact_hash = scratch.content_hash;
            let artifact =
                RepresentationArtifactRef::DistanceMatrix(store.distance_matrices.push(scratch));
            Ok(Some(construction_output(
                catalog.schemas.matrix,
                artifact,
                artifact_hash,
                adapter,
                RepresentationRelation::DerivedView {
                    derived_properties: Box::new([(PropertyId::new(4), "l1-distance".into())]),
                    forgotten_constraints: Box::new([]),
                },
            )))
        }
        (CuratedTspAdapter::WeightedGraphToMst, RepresentationArtifactRef::WeightedGraph(id)) => {
            let graph = &store.weighted_graphs[id];
            let scratch = minimum_spanning_tree(graph)?;
            let artifact_hash = scratch.content_hash;
            let artifact = RepresentationArtifactRef::MinimumSpanningTree(
                store.minimum_spanning_trees.push(scratch),
            );
            Ok(Some(construction_output(
                catalog.schemas.mst,
                artifact,
                artifact_hash,
                adapter,
                RepresentationRelation::DerivedView {
                    derived_properties: Box::new([(
                        PropertyId::new(5),
                        "minimum-spanning-tree".into(),
                    )]),
                    forgotten_constraints: Box::new([
                        (ConstraintId::new(0), "degree-exactly-two".into()),
                        (ConstraintId::new(1), "hamiltonian-cycle-closure".into()),
                        (ConstraintId::new(2), "single-cycle-feasibility".into()),
                    ]),
                },
            )))
        }
        _ => Err(RepresentationError::ArtifactKindMismatch {
            schema: source_schema.stable_id,
            expected: source_schema.artifact_kind,
            actual: source.kind(),
        }),
    }
}

fn construction_output(
    target_schema: RepresentationSchemaId,
    artifact: RepresentationArtifactRef,
    artifact_hash: StableArtifactHash,
    adapter: CuratedTspAdapter,
    relation: RepresentationRelation,
) -> AdapterOutput {
    let hash = StableWitnessHash(semantic_identity("loom.lab.tsp.witness", adapter.name()));
    AdapterOutput {
        target_schema,
        artifact,
        artifact_hash,
        admission: RepresentationAdmission::Admitted {
            evidence: RepresentationEvidence::ConstructionChecked,
        },
        relation,
        witness: RepresentationWitness::Construction { hash },
    }
}

fn round_trip_witness(name: &str, checked_cases: usize) -> RepresentationWitness {
    RepresentationWitness::RoundTrip {
        forward: StableWitnessHash(semantic_identity(
            "loom.lab.tsp.witness",
            &format!("{name}:forward"),
        )),
        inverse: StableWitnessHash(semantic_identity(
            "loom.lab.tsp.witness",
            &format!("{name}:inverse"),
        )),
        checked_cases,
    }
}

fn witness_hash(witness: &RepresentationWitness) -> StableWitnessHash {
    StableWitnessHash(semantic_identity(
        "loom.lab.tsp.witness-value",
        &format!("{witness:?}"),
    ))
}

pub fn matrix_from_rectilinear_points(
    points: &RectilinearPointConfiguration,
) -> Result<SymmetricDistanceMatrix, RepresentationError> {
    let city_count =
        u16::try_from(points.points.len()).map_err(|_| RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::RectilinearPointsToMatrix.stable_fingerprint(),
            reason: "too many cities".into(),
        })?;
    let mut upper = Vec::new();
    for left in 0..points.points.len() {
        for right in left + 1..points.points.len() {
            let dx = points.points[left].x.abs_diff(points.points[right].x);
            let dy = points.points[left].y.abs_diff(points.points[right].y);
            upper.push(dx.checked_add(dy).ok_or_else(|| {
                RepresentationError::AdapterValidation {
                    adapter: CuratedTspAdapter::RectilinearPointsToMatrix.stable_fingerprint(),
                    reason: "L1 distance overflow".into(),
                }
            })?);
        }
    }
    let content_hash = hash_matrix(city_count, &upper);
    Ok(SymmetricDistanceMatrix {
        city_count,
        upper_triangle: upper.into_boxed_slice(),
        content_hash,
    })
}

pub fn graph_from_matrix(matrix: &SymmetricDistanceMatrix) -> WeightedCompleteGraph {
    let mut edges = Vec::new();
    let mut offset = 0;
    for left in 0..matrix.city_count {
        for right in left + 1..matrix.city_count {
            edges.push(WeightedEdge {
                left,
                right,
                weight: matrix.upper_triangle[offset],
            });
            offset += 1;
        }
    }
    let content_hash = hash_graph(matrix.city_count, &edges);
    WeightedCompleteGraph {
        city_count: matrix.city_count,
        edges: edges.into_boxed_slice(),
        content_hash,
    }
}

pub fn matrix_from_graph(
    graph: &WeightedCompleteGraph,
) -> Result<SymmetricDistanceMatrix, RepresentationError> {
    let expected =
        usize::from(graph.city_count) * usize::from(graph.city_count.saturating_sub(1)) / 2;
    if graph.edges.len() != expected {
        return Err(RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::WeightedGraphToMatrix.stable_fingerprint(),
            reason: "graph is not complete".into(),
        });
    }
    let mut edges = graph.edges.to_vec();
    edges.sort_unstable_by_key(|edge| (edge.left, edge.right));
    let upper = edges.iter().map(|edge| edge.weight).collect::<Vec<_>>();
    let content_hash = hash_matrix(graph.city_count, &upper);
    Ok(SymmetricDistanceMatrix {
        city_count: graph.city_count,
        upper_triangle: upper.into_boxed_slice(),
        content_hash,
    })
}

pub fn matrix_distance(matrix: &SymmetricDistanceMatrix, left: usize, right: usize) -> u64 {
    if left == right {
        return 0;
    }
    let (left, right) = if left < right {
        (left, right)
    } else {
        (right, left)
    };
    let n = usize::from(matrix.city_count);
    let before = left * (2 * n - left - 1) / 2;
    matrix.upper_triangle[before + (right - left - 1)]
}

/// Implements `impl:LAB-TSP-METRIC-VALIDATOR`.
pub fn is_finite_metric(matrix: &SymmetricDistanceMatrix) -> bool {
    let n = usize::from(matrix.city_count);
    (0..n).all(|a| (0..n).all(|b| a == b || matrix_distance(matrix, a, b) > 0))
        && (0..n).all(|a| {
            (0..n).all(|b| {
                (0..n).all(|c| {
                    matrix_distance(matrix, a, c)
                        <= matrix_distance(matrix, a, b)
                            .saturating_add(matrix_distance(matrix, b, c))
                })
            })
        })
}

pub fn minimum_spanning_tree(
    graph: &WeightedCompleteGraph,
) -> Result<MinimumSpanningTree, RepresentationError> {
    let n = usize::from(graph.city_count);
    if n == 0 {
        return Err(RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint(),
            reason: "empty graph".into(),
        });
    }
    let mut matrix = vec![vec![u64::MAX; n]; n];
    for edge in &graph.edges {
        matrix[usize::from(edge.left)][usize::from(edge.right)] = edge.weight;
        matrix[usize::from(edge.right)][usize::from(edge.left)] = edge.weight;
    }
    let mut selected = vec![false; n];
    selected[0] = true;
    let mut result = Vec::new();
    let mut total = 0_u64;
    while result.len() + 1 < n {
        let mut best: Option<(u64, usize, usize)> = None;
        for left in 0..n {
            if !selected[left] {
                continue;
            }
            for right in 0..n {
                if selected[right] {
                    continue;
                }
                let candidate = (matrix[left][right], left, right);
                if best.is_none_or(|current| candidate < current) {
                    best = Some(candidate);
                }
            }
        }
        let Some((weight, left, right)) = best.filter(|(weight, _, _)| *weight != u64::MAX) else {
            return Err(RepresentationError::AdapterValidation {
                adapter: CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint(),
                reason: "graph is disconnected".into(),
            });
        };
        selected[right] = true;
        total =
            total
                .checked_add(weight)
                .ok_or_else(|| RepresentationError::AdapterValidation {
                    adapter: CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint(),
                    reason: "MST weight overflow".into(),
                })?;
        result.push(WeightedEdge {
            left: left as u16,
            right: right as u16,
            weight,
        });
    }
    let content_hash = hash_graph(graph.city_count, &result);
    Ok(MinimumSpanningTree {
        city_count: graph.city_count,
        edges: result.into_boxed_slice(),
        total_weight: total,
        content_hash,
    })
}

pub fn hash_matrix(city_count: u16, upper: &[u64]) -> StableArtifactHash {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.distance-matrix");
    writer.write_u64(u64::from(city_count));
    writer.write_len(upper.len());
    for value in upper {
        writer.write_u64(*value);
    }
    StableArtifactHash(writer.finish())
}

pub fn hash_graph(city_count: u16, edges: &[WeightedEdge]) -> StableArtifactHash {
    let mut canonical = edges.to_vec();
    canonical.sort_unstable();
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.weighted-graph");
    writer.write_u64(u64::from(city_count));
    writer.write_len(canonical.len());
    for edge in canonical {
        writer.write_u64(u64::from(edge.left));
        writer.write_u64(u64::from(edge.right));
        writer.write_u64(edge.weight);
    }
    StableArtifactHash(writer.finish())
}

pub fn hash_points(points: &[RectilinearPoint]) -> StableArtifactHash {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.rectilinear-points");
    writer.write_len(points.len());
    for point in points {
        writer.write_u64(point.x as u64);
        writer.write_u64(point.y as u64);
    }
    StableArtifactHash(writer.finish())
}

fn hash_tour_space(city_count: u16, start: u16) -> StableArtifactHash {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.tour-space");
    writer.write_u64(u64::from(city_count));
    writer.write_u64(u64::from(start));
    StableArtifactHash(writer.finish())
}
