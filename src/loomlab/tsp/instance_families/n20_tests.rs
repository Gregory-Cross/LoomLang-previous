//! PROPOSED: Qualification fixtures only; no registered study seed is used.

use super::*;
use crate::loomlab::tsp::{TspInstanceFamily, matrix_distance};

#[path = "n20_tests/frozen_family_v1.rs"]
mod frozen_family;
#[path = "n20_tests/frozen_generators_v1.rs"]
mod frozen_generators;

fn parameters() -> Vec<FamilyParameters> {
    vec![
        FamilyParameters::RoundedEuclidean {
            coordinate_bound: 1000,
        },
        FamilyParameters::ClusteredRectilinear {
            clusters: 3,
            radius: 10,
            separation: 200,
        },
        FamilyParameters::RandomMetric { weight_bound: 100 },
        FamilyParameters::NonMetric { weight_bound: 100 },
        FamilyParameters::AsymmetricRandom { weight_bound: 100 },
        FamilyParameters::DirectionalMetric {
            weight_bound: 100,
            potential_bound: 100,
        },
        FamilyParameters::TreeMetric {
            edge_weight_dispersion: 100,
        },
        FamilyParameters::Ultrametric {
            increment_bound: 20,
        },
        FamilyParameters::CircularKalmanson {
            cycle_edge_bound: 100,
        },
    ]
}

fn frozen_parameters(p: &FamilyParameters) -> frozen_family::FamilyParameters {
    use frozen_family::FamilyParameters as F;
    match *p {
        FamilyParameters::RoundedEuclidean { coordinate_bound } => {
            F::RoundedEuclidean { coordinate_bound }
        }
        FamilyParameters::ClusteredRectilinear {
            clusters,
            radius,
            separation,
        } => F::ClusteredRectilinear {
            clusters,
            radius,
            separation,
        },
        FamilyParameters::RandomMetric { weight_bound } => F::RandomMetric { weight_bound },
        FamilyParameters::NonMetric { weight_bound } => F::NonMetric { weight_bound },
        FamilyParameters::AsymmetricRandom { weight_bound } => F::AsymmetricRandom { weight_bound },
        FamilyParameters::DirectionalMetric {
            weight_bound,
            potential_bound,
        } => F::DirectionalMetric {
            weight_bound,
            potential_bound,
        },
        FamilyParameters::TreeMetric {
            edge_weight_dispersion,
        } => F::TreeMetric {
            edge_weight_dispersion,
        },
        FamilyParameters::Ultrametric { increment_bound } => F::Ultrametric { increment_bound },
        FamilyParameters::CircularKalmanson { cycle_edge_bound } => {
            F::CircularKalmanson { cycle_edge_bound }
        }
    }
}

// Deliberately separate enumeration of actual-table predicates. This checks the
// complete comparison counts and first-witness consistency at every new size.
fn assert_properties(n: usize, c: &[u64], p: &CheckedFamilyProperties) {
    let d = |i: usize, j: usize| u128::from(c[i * n + j]);
    let mut holds = [true; 7];
    let mut counts = [0_u64; 7];
    for i in 0..n {
        holds[0] &= d(i, i) == 0;
        counts[0] += 1;
        for j in 0..n {
            if i != j {
                holds[1] &= d(i, j) > 0;
                counts[1] += 1;
            }
            if i < j {
                holds[2] &= d(i, j) == d(j, i);
                counts[2] += 1;
            }
            for k in 0..n {
                holds[3] &= d(i, j) <= d(i, k) + d(k, j);
                holds[4] &= d(i, j) <= d(i, k).max(d(k, j));
                counts[3] += 1;
                counts[4] += 1;
            }
        }
    }
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for e in c + 1..n {
                    let x = d(a, b) + d(c, e);
                    let y = d(a, c) + d(b, e);
                    let z = d(a, e) + d(b, c);
                    holds[5] &= x.max(y).max(z) == x + y + z - x.min(y).min(z) - x.max(y).max(z);
                    holds[6] &= x <= y && z <= y;
                    counts[5] += 1;
                    counts[6] += 2;
                }
            }
        }
    }
    for (index, actual) in [
        &p.zero_diagonal,
        &p.positive_off_diagonal,
        &p.symmetry,
        &p.triangle_inequality,
        &p.ultrametric_inequality,
        &p.tree_four_point,
        &p.kalmanson_natural_order,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(actual.holds, holds[index], "predicate {index}, n={n}");
        assert_eq!(actual.comparisons, counts[index]);
        assert_eq!(actual.first_violation.is_none(), actual.holds);
        if let Some(witness) = &actual.first_violation {
            match *witness {
                PropertyViolation::Diagonal { city, cost } => {
                    assert_eq!(d(city, city), u128::from(cost));
                    assert_ne!(cost, 0);
                }
                PropertyViolation::ZeroArc { from, to } => {
                    assert_ne!(from, to);
                    assert_eq!(d(from, to), 0);
                }
                PropertyViolation::Asymmetry {
                    left,
                    right,
                    forward,
                    reverse,
                } => {
                    assert_eq!(d(left, right), u128::from(forward));
                    assert_eq!(d(right, left), u128::from(reverse));
                    assert_ne!(forward, reverse);
                }
                PropertyViolation::Triangle {
                    from,
                    via,
                    to,
                    direct,
                    first,
                    second,
                } => {
                    assert_eq!(
                        [d(from, to), d(from, via), d(via, to)],
                        [direct.into(), first.into(), second.into()]
                    );
                    assert!(u128::from(direct) > u128::from(first) + u128::from(second));
                }
                PropertyViolation::Ultrametric {
                    from,
                    via,
                    to,
                    direct,
                    first,
                    second,
                } => {
                    assert_eq!(
                        [d(from, to), d(from, via), d(via, to)],
                        [direct.into(), first.into(), second.into()]
                    );
                    assert!(direct > first.max(second));
                }
                PropertyViolation::FourPoint {
                    cities: [a, b, c, e],
                    sums,
                } => {
                    assert_eq!(
                        sums,
                        [d(a, b) + d(c, e), d(a, c) + d(b, e), d(a, e) + d(b, c)]
                    );
                    let mut sorted = sums;
                    sorted.sort_unstable();
                    assert_ne!(sorted[1], sorted[2]);
                }
                PropertyViolation::Kalmanson {
                    cities: [a, b, c, e],
                    inequality,
                    left,
                    right,
                } => {
                    assert_eq!(right, d(a, c) + d(b, e));
                    assert_eq!(
                        left,
                        if inequality == 0 {
                            d(a, b) + d(c, e)
                        } else {
                            assert_eq!(inequality, 1);
                            d(a, e) + d(b, c)
                        }
                    );
                    assert!(left > right);
                }
            }
        }
    }
}

fn assert_families(n: usize) {
    let mut checked = 0;
    for p in parameters() {
        for seed in [0, 1, u64::MAX] {
            let a = generate_seeded_family(p.clone(), seed, n).unwrap();
            let b = generate_seeded_family(p.clone(), seed, n).unwrap();
            assert_eq!(a, b);
            assert_eq!(a.costs().len(), n * n);
            let m = a.manifest();
            assert_eq!(m.n, n);
            assert_eq!(m.generator_version, 1);
            assert_eq!(
                m.rng,
                "lcg6364136223846793005_add1442695040888963407_shift24_mod_v1"
            );
            assert_eq!(m.parameters, p);
            assert_properties(n, a.costs(), &m.properties);
            assert_eq!(m.symmetric, m.properties.symmetry.holds);
            assert_eq!(m.metric, m.properties.is_metric());
            assert_eq!(m.directed_metric, m.properties.is_directed_metric());
            assert_eq!(m.matrix_hash, table_hash(n, a.costs()));
            if m.symmetric {
                let adapted = a.to_symmetric_instance().unwrap();
                assert_eq!(usize::from(adapted.matrix.city_count), n);
                assert_eq!(adapted.matrix.upper_triangle.len(), n * (n - 1) / 2);
                for i in 0..n {
                    for j in 0..n {
                        assert_eq!(matrix_distance(&adapted.matrix, i, j), a.costs()[i * n + j]);
                    }
                }
            } else {
                assert!(matches!(
                    a.to_symmetric_instance(),
                    Err(FamilyError::NotSymmetric)
                ));
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 27);
    println!(
        "SOURCE: qualification n={n}; all9 families,3 non-study seeds, full actual-table predicates and adapters PASS"
    );
}

#[test]
fn l0040_families_n6() {
    assert_families(6);
}
#[test]
fn l0040_families_n8() {
    assert_families(8);
}
#[test]
fn l0040_families_n12() {
    assert_families(12);
}
#[test]
fn l0040_families_n16() {
    assert_families(16);
}
#[test]
fn l0040_families_n20() {
    assert_families(20);
}

#[test]
fn l0040_old_size_cost_and_manifest_bytes_preserved() {
    let mut checked = 0;
    for n in 6..=10 {
        for p in parameters() {
            for seed in [0, 1, u64::MAX] {
                let old =
                    frozen_family::generate_seeded_family(frozen_parameters(&p), seed, n).unwrap();
                let new = generate_seeded_family(p.clone(), seed, n).unwrap();
                assert_eq!(new.costs(), old.costs());
                assert_eq!(
                    serde_json::to_vec(new.manifest()).unwrap(),
                    serde_json::to_vec(old.manifest()).unwrap()
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 135);
    println!(
        "SOURCE: frozen R3 comparison135 old-size family costs and complete serialized manifests PASS"
    );
}

#[test]
fn l0040_reused_constructor_sizes_and_old_bytes() {
    let mut new_cases = 0;
    let mut old_cases = 0;
    for f in TspInstanceFamily::ALL {
        for variant in 0..=3 {
            let p = TspGenerationParameters::for_variant(f, variant);
            for seed in [0, u64::MAX] {
                for n in [6, 8, 12, 16, 20] {
                    let a = DeterministicTspInstance::for_parameters(seed, n, &p);
                    let costs = dense_existing(a).unwrap();
                    let properties = check_family_properties(n, &costs).unwrap();
                    assert!(properties.is_metric());
                    assert_properties(n, &costs, &properties);
                    new_cases += 1;
                }
                for n in 6..=10 {
                    let a = DeterministicTspInstance::for_parameters(seed, n, &p);
                    let b =
                        frozen_generators::DeterministicTspInstance::for_parameters(seed, n, &p);
                    assert_eq!(a.matrix, b.matrix);
                    assert_eq!(a.rectilinear_points, b.rectilinear_points);
                    assert_eq!(
                        a.matrix
                            .upper_triangle
                            .iter()
                            .flat_map(|v| v.to_le_bytes())
                            .collect::<Vec<_>>(),
                        b.matrix
                            .upper_triangle
                            .iter()
                            .flat_map(|v| v.to_le_bytes())
                            .collect::<Vec<_>>()
                    );
                    old_cases += 1;
                }
            }
        }
    }
    assert_eq!((new_cases, old_cases), (200, 200));
    println!(
        "SOURCE: five reused constructors,4 parameter variants,5 sizes:200 cases;200 old-size byte comparisons PASS"
    );
}

#[test]
fn l0040_checked_limits_shapes_and_counter_refusal() {
    for n in [0, 1, 5, 21, usize::MAX] {
        assert!(
            matches!(generate_seeded_family(FamilyParameters::RandomMetric{weight_bound:1},0,n),Err(FamilyError::UnsupportedSize(x)) if x==n)
        );
    }
    for n in [0, 1, 21, usize::MAX] {
        assert!(
            matches!(check_family_properties(n,&[]),Err(FamilyError::UnsupportedSize(x)) if x==n)
        );
    }
    for n in [6, 8, 12, 16, 20] {
        assert!(
            matches!(check_family_properties(n,&vec![0;n*n-1]),Err(FamilyError::InvalidShape{expected,actual}) if expected==n*n && actual==n*n-1)
        );
    }
    assert!(matches!(
        family_vec::<u64>(401),
        Err(FamilyError::AllocationLimit)
    ));
    assert!(matches!(
        family_vec::<u64>(usize::MAX),
        Err(FamilyError::ArithmeticOverflow)
    ));
    let mut counter = ExactPropertyCheck {
        holds: true,
        comparisons: u64::MAX,
        first_violation: None,
    };
    assert_eq!(counter.observe(None), Err(FamilyError::ArithmeticOverflow));
    assert!(counter.holds);
    assert_eq!(counter.comparisons, u64::MAX);
    assert_eq!(counter.first_violation, None);
    for n in [12, 16, 20] {
        let mut costs = vec![u64::MAX; n * n];
        for i in 0..n {
            costs[i * n + i] = 0;
        }
        let p = check_family_properties(n, &costs).unwrap();
        assert_properties(n, &costs, &p);
        assert!(
            p.is_metric()
                && p.ultrametric_inequality.holds
                && p.tree_four_point.holds
                && p.kalmanson_natural_order.holds
        );
        assert_eq!(p.triangle_inequality.comparisons, (n * n * n) as u64);
    }
    for n in [11, 13, 15, 17, 19] {
        assert_families(n);
    }
}

#[test]
fn l0040_maximum_parameters_n20_and_reused_allocations() {
    let max = u16::MAX;
    let high = vec![
        FamilyParameters::RoundedEuclidean {
            coordinate_bound: 1_000_000,
        },
        FamilyParameters::ClusteredRectilinear {
            clusters: 20,
            radius: 1,
            separation: max,
        },
        FamilyParameters::RandomMetric { weight_bound: max },
        FamilyParameters::NonMetric { weight_bound: max },
        FamilyParameters::AsymmetricRandom { weight_bound: max },
        FamilyParameters::DirectionalMetric {
            weight_bound: max,
            potential_bound: max,
        },
        FamilyParameters::TreeMetric {
            edge_weight_dispersion: max,
        },
        FamilyParameters::Ultrametric {
            increment_bound: max,
        },
        FamilyParameters::CircularKalmanson {
            cycle_edge_bound: max,
        },
    ];
    for p in high {
        let a = generate_seeded_family(p, u64::MAX, 20).unwrap();
        assert_properties(20, a.costs(), &a.manifest().properties);
        assert_eq!(a.costs().len(), 400);
    }
    let legacy = vec![
        TspGenerationParameters::Rectilinear {
            aspect_x: max,
            aspect_y: max,
            coordinate_dispersion: max,
            collinear_period: max,
            hull_bias: max,
        },
        TspGenerationParameters::ClusteredRectilinear {
            cluster_count: max,
            intra_cluster_radius: max,
            inter_cluster_separation: max,
            cluster_size_imbalance: max,
        },
        TspGenerationParameters::WeightedTreeMetric {
            maximum_degree: max,
            branch_depth_bias: max,
            edge_weight_dispersion: max,
            star_bias: max,
        },
        TspGenerationParameters::NearTreeMetric {
            maximum_degree: max,
            added_non_tree_edges: max,
            shortcut_weight_bound: max,
            preserve_hub: true,
        },
        TspGenerationParameters::GeneralFiniteMetric {
            source_density_numerator: max,
            source_density_denominator: max,
            edge_weight_dispersion: max,
            degeneracy_modulus: max,
            symmetric: true,
        },
    ];
    for p in legacy {
        let a = DeterministicTspInstance::for_parameters(u64::MAX, 20, &p);
        let costs = dense_existing(a).unwrap();
        let properties = check_family_properties(20, &costs).unwrap();
        assert!(properties.is_metric());
        assert_properties(20, &costs, &properties);
    }
}
