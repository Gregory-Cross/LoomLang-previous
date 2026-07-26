use crate::loomlab::fingerprint::StableRepresentationHash;
use crate::loomlab::metrics::{
    ExactMetricValue, MetricAcquisitionReport, MetricBundle, MetricKey, MetricObservation,
    ReuseScope, WorkUnits,
};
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
    observe_deployable_metrics_with_acquisition(matrix, matrix_view, mst, points).bundle
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditedMetricObservations {
    pub bundle: MetricBundle,
    pub acquisition: Box<[MetricAcquisitionReport]>,
}

/// Implements `impl:LAB-TSP-METRIC-ACQUISITION`.
pub fn observe_deployable_metrics_with_acquisition(
    matrix: &SymmetricDistanceMatrix,
    matrix_view: StableRepresentationHash,
    mst: Option<(&MinimumSpanningTree, StableRepresentationHash)>,
    points: Option<(&RectilinearPointConfiguration, StableRepresentationHash)>,
) -> AuditedMetricObservations {
    let mut observations = Vec::new();
    let mut acquisition = Vec::new();
    push_metric(
        &mut observations,
        &mut acquisition,
        MetricKey::CityCount,
        matrix_view,
        u64::from(matrix.city_count),
        1,
        "SymmetricDistanceMatrix",
        false,
    );
    let minimum = matrix.upper_triangle.iter().copied().min().unwrap_or(0);
    let maximum = matrix.upper_triangle.iter().copied().max().unwrap_or(0);
    push_metric(
        &mut observations,
        &mut acquisition,
        MetricKey::MinimumEdgeWeight,
        matrix_view,
        minimum,
        matrix.upper_triangle.len() as u64,
        "SymmetricDistanceMatrix",
        true,
    );
    push_metric(
        &mut observations,
        &mut acquisition,
        MetricKey::MaximumEdgeWeight,
        matrix_view,
        maximum,
        matrix.upper_triangle.len() as u64,
        "SymmetricDistanceMatrix",
        true,
    );
    push_metric(
        &mut observations,
        &mut acquisition,
        MetricKey::EdgeWeightDispersion,
        matrix_view,
        maximum.saturating_sub(minimum),
        matrix.upper_triangle.len() as u64,
        "SymmetricDistanceMatrix",
        true,
    );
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
    push_metric(
        &mut observations,
        &mut acquisition,
        MetricKey::TriangleInequalitySlack,
        matrix_view,
        slack,
        slack_work,
        "SymmetricDistanceMatrix",
        true,
    );
    if let Some((mst, view)) = mst {
        push_metric(
            &mut observations,
            &mut acquisition,
            MetricKey::MstWeight,
            view,
            mst.total_weight,
            mst.edges.len() as u64,
            "MinimumSpanningTree",
            false,
        );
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
        push_metric(
            &mut observations,
            &mut acquisition,
            MetricKey::MaximumMstDegree,
            view,
            degree.into_iter().max().unwrap_or(0),
            mst.edges.len() as u64,
            "MinimumSpanningTree",
            true,
        );
        push_metric(
            &mut observations,
            &mut acquisition,
            MetricKey::LargestMstEdgeGap,
            view,
            gap,
            mst.edges.len() as u64,
            "MinimumSpanningTree",
            true,
        );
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
        push_metric(
            &mut observations,
            &mut acquisition,
            MetricKey::RectilinearClusterSeparation,
            view,
            separation,
            xs.len() as u64,
            "RectilinearPointConfiguration2D",
            false,
        );
    }
    AuditedMetricObservations {
        bundle: MetricBundle::new(observations),
        acquisition: acquisition.into_boxed_slice(),
    }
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

#[allow(clippy::too_many_arguments)]
fn push_metric(
    observations: &mut Vec<MetricObservation>,
    acquisition: &mut Vec<MetricAcquisitionReport>,
    metric: MetricKey,
    representation: StableRepresentationHash,
    value: u64,
    work: u64,
    source_representation: &str,
    reused: bool,
) {
    observations.push(integer(metric, representation, value, work));
    acquisition.push(MetricAcquisitionReport {
        metric,
        source_representation: source_representation.into(),
        construction_work_charged: WorkUnits(u64::from(!reused)),
        metric_work_charged: WorkUnits(work),
        reused_existing_representation: reused,
        reuse_scope: ReuseScope::PerInstanceRepresentation,
    });
}
