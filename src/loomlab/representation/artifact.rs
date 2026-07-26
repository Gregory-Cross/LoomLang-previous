//! Rust-typed artifact storage with Loom-level semantic schemas.

use crate::loomlab::fingerprint::StableArtifactHash;
use crate::loomlab::ids::{
    DistanceMatrixArtifactId, MstArtifactId, RectilinearPointArtifactId, TourSpaceArtifactId,
    TspProblemArtifactId, WeightedGraphArtifactId,
};
use cranelift_entity::PrimaryMap;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    TspProblem,
    DistanceMatrix,
    WeightedGraph,
    RectilinearPointConfiguration,
    MinimumSpanningTree,
    TourPermutationSpace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RepresentationArtifactRef {
    TspProblem(TspProblemArtifactId),
    DistanceMatrix(DistanceMatrixArtifactId),
    WeightedGraph(WeightedGraphArtifactId),
    RectilinearPoints(RectilinearPointArtifactId),
    MinimumSpanningTree(MstArtifactId),
    TourPermutationSpace(TourSpaceArtifactId),
}

impl RepresentationArtifactRef {
    pub const fn kind(self) -> ArtifactKind {
        match self {
            Self::TspProblem(_) => ArtifactKind::TspProblem,
            Self::DistanceMatrix(_) => ArtifactKind::DistanceMatrix,
            Self::WeightedGraph(_) => ArtifactKind::WeightedGraph,
            Self::RectilinearPoints(_) => ArtifactKind::RectilinearPointConfiguration,
            Self::MinimumSpanningTree(_) => ArtifactKind::MinimumSpanningTree,
            Self::TourPermutationSpace(_) => ArtifactKind::TourPermutationSpace,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TspProblemArtifact {
    pub city_count: u16,
    pub distance_matrix: DistanceMatrixArtifactId,
    pub rectilinear_points: Option<RectilinearPointArtifactId>,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymmetricDistanceMatrix {
    pub city_count: u16,
    pub upper_triangle: Box<[u64]>,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct WeightedEdge {
    pub left: u16,
    pub right: u16,
    pub weight: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightedCompleteGraph {
    pub city_count: u16,
    pub edges: Box<[WeightedEdge]>,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RectilinearPoint {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RectilinearPointConfiguration {
    pub points: Box<[RectilinearPoint]>,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumSpanningTree {
    pub city_count: u16,
    pub edges: Box<[WeightedEdge]>,
    pub total_weight: u64,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourPermutationSpace {
    pub city_count: u16,
    pub fixed_start_city: u16,
    pub content_hash: StableArtifactHash,
}

#[derive(Clone, Default)]
pub struct TspArtifactStore {
    pub problems: PrimaryMap<TspProblemArtifactId, TspProblemArtifact>,
    pub distance_matrices: PrimaryMap<DistanceMatrixArtifactId, SymmetricDistanceMatrix>,
    pub weighted_graphs: PrimaryMap<WeightedGraphArtifactId, WeightedCompleteGraph>,
    pub rectilinear_points: PrimaryMap<RectilinearPointArtifactId, RectilinearPointConfiguration>,
    pub minimum_spanning_trees: PrimaryMap<MstArtifactId, MinimumSpanningTree>,
    pub tour_spaces: PrimaryMap<TourSpaceArtifactId, TourPermutationSpace>,
}

impl TspArtifactStore {
    pub fn artifact_hash(&self, artifact: RepresentationArtifactRef) -> Option<StableArtifactHash> {
        match artifact {
            RepresentationArtifactRef::TspProblem(id) => {
                self.problems.get(id).map(|artifact| artifact.content_hash)
            }
            RepresentationArtifactRef::DistanceMatrix(id) => self
                .distance_matrices
                .get(id)
                .map(|artifact| artifact.content_hash),
            RepresentationArtifactRef::WeightedGraph(id) => self
                .weighted_graphs
                .get(id)
                .map(|artifact| artifact.content_hash),
            RepresentationArtifactRef::RectilinearPoints(id) => self
                .rectilinear_points
                .get(id)
                .map(|artifact| artifact.content_hash),
            RepresentationArtifactRef::MinimumSpanningTree(id) => self
                .minimum_spanning_trees
                .get(id)
                .map(|artifact| artifact.content_hash),
            RepresentationArtifactRef::TourPermutationSpace(id) => self
                .tour_spaces
                .get(id)
                .map(|artifact| artifact.content_hash),
        }
    }
}
