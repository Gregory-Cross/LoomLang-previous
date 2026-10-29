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
    let canonical_pairs = (0..graph.city_count)
        .flat_map(|left| ((left + 1)..graph.city_count).map(move |right| (left, right)));
    if !edges
        .iter()
        .map(|edge| (edge.left, edge.right))
        .eq(canonical_pairs)
    {
        return Err(RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::WeightedGraphToMatrix.stable_fingerprint(),
            reason: "graph edges are not unique canonical pairs".into(),
        });
    }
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
    if graph.edges.iter().any(|edge| {
        edge.left >= graph.city_count || edge.right >= graph.city_count || edge.left == edge.right
    }) {
        return Err(RepresentationError::AdapterValidation {
            adapter: CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint(),
            reason: "graph edge endpoints must be distinct and in range".into(),
        });
    }
    let mut matrix = vec![vec![None; n]; n];
    for edge in &graph.edges {
        let left = usize::from(edge.left);
        let right = usize::from(edge.right);
        if matrix[left][right].is_some() {
            return Err(RepresentationError::AdapterValidation {
                adapter: CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint(),
                reason: "graph repeats an undirected edge".into(),
            });
        }
        matrix[left][right] = Some(edge.weight);
        matrix[right][left] = Some(edge.weight);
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
                let Some(weight) = matrix[left][right] else {
                    continue;
                };
                let candidate = (weight, left, right);
                if best.is_none_or(|current| candidate < current) {
                    best = Some(candidate);
                }
            }
        }
        let Some((weight, left, right)) = best else {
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
#[cfg(test)]
mod codex_l_0033 {
    use super::*;

    fn graph(n: u16, edges: &[(u16, u16, u64)]) -> WeightedCompleteGraph {
        WeightedCompleteGraph {
            city_count: n,
            edges: edges
                .iter()
                .map(|&(left, right, weight)| WeightedEdge {
                    left,
                    right,
                    weight,
                })
                .collect(),
            content_hash: StableArtifactHash(semantic_identity("test.graph", "l0033")),
        }
    }

    #[test]
    fn graph_matrix_rejects_reverse_duplicate_missing_pair() {
        for edges in [
            [(0, 1, 2), (1, 0, 3), (1, 2, 4)],
            [(0, 1, 2), (0, 1, 3), (1, 2, 4)],
            [(0, 0, 2), (0, 2, 3), (1, 2, 4)],
            [(0, 1, 2), (0, 3, 3), (1, 2, 4)],
        ] {
            assert!(
                matrix_from_graph(&graph(3, &edges)).is_err(),
                "malformed edges: {edges:?}"
            );
        }
        let shuffled = graph(3, &[(1, 2, 4), (0, 1, 2), (0, 2, 3)]);
        let matrix = matrix_from_graph(&shuffled).unwrap();
        assert_eq!(&*matrix.upper_triangle, &[2, 3, 4]);
        let recovered = graph_from_matrix(&matrix);
        assert_eq!(
            recovered
                .edges
                .iter()
                .map(|e| (e.left, e.right, e.weight))
                .collect::<Vec<_>>(),
            [(0, 1, 2), (0, 2, 3), (1, 2, 4)]
        );
        assert!(matrix_from_graph(&graph(3, &[(0, 1, 2)])).is_err());
    }

    #[test]
    fn mst_accepts_single_maximum_finite_edge() {
        let tree = minimum_spanning_tree(&graph(2, &[(0, 1, u64::MAX)])).unwrap();
        assert_eq!(tree.total_weight, u64::MAX);
        assert_eq!(tree.edges.len(), 1);
        assert_eq!(
            (
                tree.edges[0].left,
                tree.edges[0].right,
                tree.edges[0].weight
            ),
            (0, 1, u64::MAX)
        );
        assert_eq!(
            minimum_spanning_tree(&graph(3, &[(0, 1, 1), (0, 2, 2), (1, 2, 1)]))
                .unwrap()
                .total_weight,
            2
        );
        assert!(minimum_spanning_tree(&graph(3, &[(0, 1, 1)])).is_err());
        let overflow = minimum_spanning_tree(&graph(
            3,
            &[(0, 1, u64::MAX), (0, 2, u64::MAX), (1, 2, u64::MAX)],
        ));
        assert!(
            matches!(overflow, Err(RepresentationError::AdapterValidation { reason, .. }) if reason == "MST weight overflow")
        );
    }
}

#[cfg(test)]
mod codex_l_0036 {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn graph(n: u16, edges: &[(u16, u16, u64)]) -> WeightedCompleteGraph {
        let edges: Box<[_]> = edges
            .iter()
            .map(|&(left, right, weight)| WeightedEdge {
                left,
                right,
                weight,
            })
            .collect();
        WeightedCompleteGraph {
            city_count: n,
            content_hash: hash_graph(n, &edges),
            edges,
        }
    }

    fn refuses_without_publication(label: &str, input: WeightedCompleteGraph) -> bool {
        let expected_adapter = CuratedTspAdapter::WeightedGraphToMst.stable_fingerprint();
        let direct = catch_unwind(|| minimum_spanning_tree(&input));
        let direct_refused = matches!(
            &direct,
            Ok(Err(RepresentationError::AdapterValidation { adapter, .. }))
                if adapter == &expected_adapter
        );
        println!("SOURCE {label} direct={direct:?}");

        let catalog = CuratedTspKnowledgeSource::new(false);
        let mut store = TspArtifactStore::default();
        let sentinel = minimum_spanning_tree(&graph(2, &[(0, 1, 11)])).unwrap();
        store.minimum_spanning_trees.push(sentinel.clone());
        let id = store.weighted_graphs.push(input.clone());
        let result = catch_unwind(AssertUnwindSafe(|| {
            execute_curated_adapter(
                CuratedTspAdapter::WeightedGraphToMst,
                catalog.schema(catalog.schemas.graph).unwrap(),
                RepresentationArtifactRef::WeightedGraph(id),
                &mut store,
                &catalog,
            )
        }));
        let adapter_refused = matches!(
            &result,
            Ok(Err(RepresentationError::AdapterValidation { adapter, .. }))
                if adapter == &expected_adapter
        );
        let preserved = store.minimum_spanning_trees.values().eq([&sentinel])
            && store.weighted_graphs.values().eq([&input])
            && store.problems.is_empty()
            && store.distance_matrices.is_empty()
            && store.rectilinear_points.is_empty()
            && store.tour_spaces.is_empty();
        println!(
            "SOURCE {label} adapter={result:?}; direct_refused={direct_refused}; adapter_refused={adapter_refused}; store_preserved={preserved}"
        );
        direct_refused && adapter_refused && preserved
    }

    #[test]
    fn mst_rejects_out_of_range_graph_endpoint_without_panic() {
        let mut all_refused = true;
        for (label, edges) in [
            ("C399-01-right", [(0, 1, 2), (0, 3, 3), (1, 2, 4)]),
            ("C399-01-left", [(0, 1, 2), (3, 0, 3), (1, 2, 4)]),
            (
                "C399-01-max-endpoint",
                [(0, 1, 2), (0, u16::MAX, 3), (1, 2, 4)],
            ),
        ] {
            all_refused &= refuses_without_publication(label, graph(3, &edges));
        }
        assert!(
            all_refused,
            "C399-01: invalid endpoints must return AdapterValidation without panic or publication"
        );
    }

    #[test]
    fn mst_rejects_duplicate_undirected_pairs_in_every_order() {
        let source = [(0, 1, 2), (1, 0, 3), (1, 2, 4)];
        let mut all_refused = true;
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let edges = order.map(|i| source[i]);
            all_refused &= refuses_without_publication(
                &format!("C399-01-reverse-{order:?}"),
                graph(3, &edges),
            );
        }
        for (label, edges) in [
            (
                "C399-01-same-orientation",
                [(0, 1, 2), (0, 1, 3), (1, 2, 4)],
            ),
            ("C399-01-equal-weight", [(0, 1, 2), (0, 1, 2), (1, 2, 4)]),
            (
                "C399-01-MAX-duplicate",
                [(0, 1, u64::MAX), (1, 0, u64::MAX), (1, 2, 0)],
            ),
            ("C399-01-loop", [(0, 0, 1), (0, 1, 2), (1, 2, 4)]),
        ] {
            all_refused &= refuses_without_publication(label, graph(3, &edges));
        }
        assert!(
            all_refused,
            "C399-01: repeated undirected pairs and loops must refuse deterministically before publication"
        );
    }

    #[test]
    fn mst_preserves_sparse_ties_maximum_and_checked_failures() {
        let sparse = [(2, 3, 4), (1, 0, 2), (2, 1, 3)];
        let tree = minimum_spanning_tree(&graph(4, &sparse)).unwrap();
        assert_eq!(tree.total_weight, 9);
        assert_eq!(
            &*tree.edges,
            &[
                WeightedEdge {
                    left: 0,
                    right: 1,
                    weight: 2
                },
                WeightedEdge {
                    left: 1,
                    right: 2,
                    weight: 3
                },
                WeightedEdge {
                    left: 2,
                    right: 3,
                    weight: 4
                },
            ]
        );
        let reordered = [(1, 2, 3), (3, 2, 4), (0, 1, 2)];
        assert_eq!(minimum_spanning_tree(&graph(4, &reordered)).unwrap(), tree);
        let ties = [(1, 2, 5), (2, 0, 5), (0, 1, 5)];
        let tied = minimum_spanning_tree(&graph(3, &ties)).unwrap();
        assert_eq!(tied.total_weight, 10);
        assert_eq!(
            &*tied.edges,
            &[
                WeightedEdge {
                    left: 0,
                    right: 1,
                    weight: 5
                },
                WeightedEdge {
                    left: 0,
                    right: 2,
                    weight: 5
                },
            ]
        );
        assert_eq!(
            minimum_spanning_tree(&graph(2, &[(1, 0, u64::MAX)]))
                .unwrap()
                .total_weight,
            u64::MAX
        );
        assert_eq!(
            minimum_spanning_tree(&graph(3, &[(0, 1, u64::MAX), (1, 2, 0)]))
                .unwrap()
                .total_weight,
            u64::MAX
        );
        assert_eq!(
            minimum_spanning_tree(&graph(1, &[])).unwrap().total_weight,
            0
        );
        assert!(minimum_spanning_tree(&graph(0, &[])).is_err());
        assert!(
            matches!(minimum_spanning_tree(&graph(3, &[(0, 1, 2)])), Err(RepresentationError::AdapterValidation { reason, .. }) if reason == "graph is disconnected")
        );
        assert!(
            matches!(minimum_spanning_tree(&graph(3, &[(0, 1, u64::MAX), (1, 2, 1)])), Err(RepresentationError::AdapterValidation { reason, .. }) if reason == "MST weight overflow")
        );

        let catalog = CuratedTspKnowledgeSource::new(false);
        let mut store = TspArtifactStore::default();
        let id = store.weighted_graphs.push(graph(4, &sparse));
        let output = execute_curated_adapter(
            CuratedTspAdapter::WeightedGraphToMst,
            catalog.schema(catalog.schemas.graph).unwrap(),
            RepresentationArtifactRef::WeightedGraph(id),
            &mut store,
            &catalog,
        )
        .unwrap()
        .unwrap();
        let RepresentationArtifactRef::MinimumSpanningTree(tree_id) = output.artifact else {
            panic!("expected MST publication");
        };
        assert_eq!(store.minimum_spanning_trees.len(), 1);
        assert_eq!(store.minimum_spanning_trees[tree_id], tree);
        assert_eq!(output.artifact_hash, tree.content_hash);
        println!(
            "SOURCE preservation: sparse/reversed/shuffled inputs, deterministic ties, MAX and MAX+zero, singleton, empty/disconnected/overflow refusal, valid adapter publication PASS"
        );
    }
}
