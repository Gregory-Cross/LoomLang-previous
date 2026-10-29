#![allow(dead_code)]
use crate::loomlab::representation::{
    RectilinearPoint, RectilinearPointConfiguration, SymmetricDistanceMatrix,
};
use crate::loomlab::tsp::{
    TspGenerationParameters, TspInstanceFamily, hash_matrix, hash_points,
    matrix_from_rectilinear_points,
};
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct DeterministicTspInstance {
    pub matrix: SymmetricDistanceMatrix,
    pub rectilinear_points: Option<RectilinearPointConfiguration>,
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
        assert!((6..=10).contains(&city_count));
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
        assert!((6..=10).contains(&city_count));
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
        assert!((6..=10).contains(&city_count));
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
        assert!((6..=10).contains(&city_count));
        let mut state = seed;
        let mut edges = Vec::with_capacity(city_count + usize::from(added_non_tree_edges));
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
        assert!((6..=10).contains(&city_count));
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
        let mut upper_triangle = Vec::with_capacity(city_count * (city_count - 1) / 2);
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
