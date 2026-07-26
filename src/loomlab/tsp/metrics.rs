use crate::loomlab::fingerprint::StableRepresentationHash;
use crate::loomlab::metrics::{ExactMetricValue, MetricBundle, MetricKey, MetricObservation};
use crate::loomlab::representation::{
    MinimumSpanningTree, RectilinearPointConfiguration, SymmetricDistanceMatrix,
};
use crate::loomlab::tsp::matrix_distance;

/// Implements `impl:LAB-TSP-METRICS`.
pub fn observe_deployable_metrics(
    matrix: &SymmetricDistanceMatrix,
    matrix_view: StableRepresentationHash,
    mst: Option<(&MinimumSpanningTree, StableRepresentationHash)>,
    points: Option<(&RectilinearPointConfiguration, StableRepresentationHash)>,
) -> MetricBundle {
    let mut observations = Vec::new();
    observations.push(integer(
        MetricKey::CityCount,
        matrix_view,
        u64::from(matrix.city_count),
        1,
    ));
    let minimum = matrix.upper_triangle.iter().copied().min().unwrap_or(0);
    let maximum = matrix.upper_triangle.iter().copied().max().unwrap_or(0);
    observations.push(integer(
        MetricKey::MinimumEdgeWeight,
        matrix_view,
        minimum,
        matrix.upper_triangle.len() as u64,
    ));
    observations.push(integer(
        MetricKey::MaximumEdgeWeight,
        matrix_view,
        maximum,
        matrix.upper_triangle.len() as u64,
    ));
    observations.push(integer(
        MetricKey::EdgeWeightDispersion,
        matrix_view,
        maximum.saturating_sub(minimum),
        matrix.upper_triangle.len() as u64,
    ));
    let n = usize::from(matrix.city_count);
    let mut slack = u64::MAX;
    let mut slack_work = 0;
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                slack_work += 1;
                slack = slack.min(
                    matrix_distance(matrix, a, b)
                        .saturating_add(matrix_distance(matrix, b, c))
                        .saturating_sub(matrix_distance(matrix, a, c)),
                );
            }
        }
    }
    observations.push(integer(
        MetricKey::TriangleInequalitySlack,
        matrix_view,
        slack,
        slack_work,
    ));
    if let Some((mst, view)) = mst {
        observations.push(integer(
            MetricKey::MstWeight,
            view,
            mst.total_weight,
            mst.edges.len() as u64,
        ));
        let mut degree = vec![0_u64; usize::from(mst.city_count)];
        let mut weights = mst.edges.iter().map(|edge| edge.weight).collect::<Vec<_>>();
        for edge in &mst.edges {
            degree[usize::from(edge.left)] += 1;
            degree[usize::from(edge.right)] += 1;
        }
        weights.sort_unstable();
        let gap = weights
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .max()
            .unwrap_or(0);
        observations.push(integer(
            MetricKey::MaximumMstDegree,
            view,
            degree.into_iter().max().unwrap_or(0),
            mst.edges.len() as u64,
        ));
        observations.push(integer(
            MetricKey::LargestMstEdgeGap,
            view,
            gap,
            mst.edges.len() as u64,
        ));
    }
    if let Some((points, view)) = points {
        let mut xs = points
            .points
            .iter()
            .map(|point| point.x)
            .collect::<Vec<_>>();
        xs.sort_unstable();
        let middle = xs.len() / 2;
        let separation = if middle == 0 || middle == xs.len() {
            0
        } else {
            xs[middle].abs_diff(xs[middle - 1])
        };
        observations.push(integer(
            MetricKey::RectilinearClusterSeparation,
            view,
            separation,
            xs.len() as u64,
        ));
    }
    MetricBundle::new(observations)
}

fn integer(
    metric: MetricKey,
    representation: StableRepresentationHash,
    value: u64,
    work: u64,
) -> MetricObservation {
    MetricObservation {
        metric,
        availability: metric.availability(),
        representation,
        value: ExactMetricValue::Integer(value),
        deterministic_work: work,
    }
}
