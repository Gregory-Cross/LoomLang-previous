use crate::loomlab::fingerprint::StableFingerprint;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricAvailability {
    OnlineDecisionTime,
    OfflinePrecomputation,
    TrainingOnly,
    OracleOnly,
}

impl MetricAvailability {
    pub const fn deployable(self) -> bool {
        matches!(self, Self::OnlineDecisionTime | Self::OfflinePrecomputation)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricKey {
    CityCount,
    MinimumEdgeWeight,
    MaximumEdgeWeight,
    EdgeWeightDispersion,
    MstWeight,
    MaximumMstDegree,
    LargestMstEdgeGap,
    TriangleInequalitySlack,
    RectilinearClusterSeparation,
    OptimalTourCost,
    HeuristicRegret,
    MstToOptRatio,
    DecisionRank,
}

impl MetricKey {
    pub const DEPLOYABLE: [Self; 9] = [
        Self::CityCount,
        Self::MinimumEdgeWeight,
        Self::MaximumEdgeWeight,
        Self::EdgeWeightDispersion,
        Self::MstWeight,
        Self::MaximumMstDegree,
        Self::LargestMstEdgeGap,
        Self::TriangleInequalitySlack,
        Self::RectilinearClusterSeparation,
    ];

    pub const fn availability(self) -> MetricAvailability {
        match self {
            Self::OptimalTourCost
            | Self::HeuristicRegret
            | Self::MstToOptRatio
            | Self::DecisionRank => MetricAvailability::OracleOnly,
            Self::MstWeight | Self::MaximumMstDegree | Self::LargestMstEdgeGap => {
                MetricAvailability::OfflinePrecomputation
            }
            _ => MetricAvailability::OnlineDecisionTime,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::CityCount => "city_count",
            Self::MinimumEdgeWeight => "minimum_edge_weight",
            Self::MaximumEdgeWeight => "maximum_edge_weight",
            Self::EdgeWeightDispersion => "edge_weight_dispersion",
            Self::MstWeight => "mst_weight",
            Self::MaximumMstDegree => "maximum_mst_degree",
            Self::LargestMstEdgeGap => "largest_mst_edge_gap",
            Self::TriangleInequalitySlack => "triangle_inequality_slack",
            Self::RectilinearClusterSeparation => "rectilinear_cluster_separation",
            Self::OptimalTourCost => "optimal_tour_cost",
            Self::HeuristicRegret => "heuristic_regret",
            Self::MstToOptRatio => "mst_to_opt_ratio",
            Self::DecisionRank => "decision_rank",
        }
    }

    pub fn stable_identity(self) -> StableFingerprint {
        crate::loomlab::fingerprint::semantic_identity("loom.lab.metric", self.name())
    }
}
