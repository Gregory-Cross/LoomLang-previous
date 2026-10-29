use super::*;

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn scalar(n: i128, d: i128) -> Scalar {
    Scalar::Rational(r(n, d))
}
fn root(n: i128, d: i128) -> Scalar {
    Scalar::SignedSquareRoot(r(n, d))
}
fn bank(n: usize, c: &[u64], direction: Direction) -> GeometryBank {
    compute(n, c, direction, Limits::default(), Options::default()).unwrap()
}
fn family(b: &GeometryBank, f: Family) -> &FamilyResult {
    b.families.iter().find(|x| x.family == f).unwrap()
}
fn value(fs: &[Feature], key: &str) -> Scalar {
    fs.iter().find(|x| x.key == key).unwrap().value
}
fn edge(b: &GeometryBank, f: Family, i: usize, j: usize, key: &str) -> Scalar {
    value(
        &family(b, f)
            .edges
            .iter()
            .find(|x| x.from == i && x.to == j)
            .unwrap()
            .features,
        key,
    )
}
fn node(b: &GeometryBank, f: Family, i: usize, key: &str) -> Scalar {
    value(
        &family(b, f)
            .nodes
            .iter()
            .find(|x| x.node == i)
            .unwrap()
            .features,
        key,
    )
}
fn pair(b: &GeometryBank, i: usize, j: usize, k: usize, key: &str) -> Scalar {
    value(
        &family(b, Family::Turn)
            .pairs
            .iter()
            .find(|x| x.from == i && x.via == j && x.to == k)
            .unwrap()
            .features,
        key,
    )
}
const TRIANGLE: [u64; 9] = [0, 3, 4, 3, 0, 5, 4, 5, 0];
const RECTANGLE: [u64; 16] = [0, 3, 5, 4, 3, 0, 4, 5, 5, 4, 0, 3, 4, 5, 3, 0];

#[test]
fn triangle_speed_and_actual_travel_turns() {
    let b = bank(3, &TRIANGLE, Direction::Undirected);
    assert_eq!(b.fit_status, FitStatus::Exact);
    let f = b.fit.as_ref().unwrap();
    assert_eq!(f.landmarks, Some((1, 2)));
    assert_eq!(f.plane_landmark, Some(0));
    assert_eq!(f.axis, Some((1, 2)));
    assert_eq!(f.x_scale_squared, r(25, 1));
    assert_eq!(f.y_scale_squared, r(144, 25));
    assert_eq!(
        f.points,
        vec![[r(9, 25), r(1, 1)], [r(0, 1), r(0, 1)], [r(1, 1), r(0, 1)]]
    );
    for e in &family(&b, Family::Speed).edges {
        assert_eq!(value(&e.features, "speed"), root(1, 1));
    }
    // Travel 0->1->2 turns by acos(-3/5), not the interior angle acos(3/5).
    assert_eq!(pair(&b, 0, 1, 2, "turn_cosine"), root(-9, 25));
    assert_eq!(pair(&b, 1, 0, 2, "turn_cosine"), root(0, 1));
    assert_eq!(pair(&b, 0, 2, 1, "turn_cosine"), root(-16, 25));
    assert_eq!(node(&b, Family::Turn, 0, "right_angle_turns"), scalar(2, 1));
    assert_eq!(
        node(&b, Family::Turn, 1, "turns_over_right_angle"),
        scalar(2, 1)
    );
    assert_eq!(
        node(&b, Family::Turn, 1, "signed_cosine_squared_mean"),
        scalar(-9, 25)
    );
    println!("SOURCE: 3-4-5 triangle: speeds=1; travel cosines 0,-3/5,-4/5; exact fit");
}

#[test]
fn directed_speed_keeps_original_arc_costs() {
    let c = [0, 4, 6, 2, 0, 6, 2, 4, 0];
    let b = bank(3, &c, Direction::Directed);
    let symmetric = bank(3, &TRIANGLE, Direction::Undirected);
    assert_eq!(b.fit, symmetric.fit);
    assert_eq!(b.fit_status, FitStatus::Exact);
    assert_eq!(edge(&b, Family::Speed, 0, 1, "speed"), root(16, 9));
    assert_eq!(edge(&b, Family::Speed, 1, 0, "speed"), root(4, 9));
    assert_eq!(family(&b, Family::Turn), family(&symmetric, Family::Turn));
    assert_eq!(family(&b, Family::Axis), family(&symmetric, Family::Axis));
    let zero = bank(2, &[0, 0, 6, 0], Direction::Directed);
    assert_eq!(edge(&zero, Family::Speed, 0, 1, "speed"), root(0, 1));
    assert_eq!(edge(&zero, Family::Speed, 1, 0, "speed"), root(4, 1));
    assert_eq!(b.costs, c);
    assert_eq!(b.direction, Direction::Directed);
    println!(
        "SOURCE: directed half-sum fit is shared; speeds 4/3 versus 2/3 stay ordered; zero cost over positive length is zero"
    );
}

#[test]
fn rank_reduction_has_visible_residual_and_nonconstant_speed() {
    let c = [0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0];
    let b = bank(4, &c, Direction::Undirected);
    assert_eq!(
        b.fit_status,
        FitStatus::Approximate {
            max_abs_residual: r(2, 3)
        }
    );
    let f = b.fit.as_ref().unwrap();
    assert_eq!(f.points[3], [r(1, 2), r(1, 3)]);
    assert_eq!(f.squared_lengths[3], r(1, 3));
    assert_eq!(edge(&b, Family::Speed, 0, 3, "speed"), root(3, 1));
    assert_eq!(edge(&b, Family::Speed, 0, 1, "speed"), root(1, 1));
    assert!(b.families.iter().all(|x| x.status == Status::Proxy));
    println!(
        "SOURCE: four equidistant cities: plane residual squared=2/3; speed sqrt(3) distinguishes the projection"
    );
}

#[test]
fn collinear_straight_and_reversal_turns() {
    let b = bank(3, &[0, 2, 5, 2, 0, 3, 5, 3, 0], Direction::Undirected);
    assert_eq!(b.fit_status, FitStatus::Exact);
    assert_eq!(b.fit.as_ref().unwrap().plane_landmark, None);
    assert_eq!(pair(&b, 0, 1, 2, "turn_cosine"), root(1, 1));
    assert_eq!(pair(&b, 1, 0, 2, "turn_cosine"), root(-1, 1));
    assert_eq!(node(&b, Family::Turn, 1, "straight_turns"), scalar(2, 1));
    assert_eq!(
        node(&b, Family::Turn, 0, "turns_over_right_angle"),
        scalar(2, 1)
    );
    assert_eq!(node(&b, Family::Axis, 1, "axis_position"), scalar(2, 5));
    assert_eq!(
        node(&b, Family::Axis, 1, "outward_membership"),
        scalar(1, 2)
    );
    assert_eq!(edge(&b, Family::Axis, 0, 1, "on_boundary"), scalar(1, 1));
    assert_eq!(
        edge(&b, Family::Axis, 0, 1, "wrong_way_weighted_progress"),
        scalar(1, 10)
    );
    println!(
        "SOURCE: line: middle is straight, endpoints reverse; all sides on boundary and memberships=1/2"
    );
}

#[test]
fn farthest_axis_sides_crossings_and_boundary_conventions() {
    let b = bank(4, &RECTANGLE, Direction::Undirected);
    assert_eq!(b.fit_status, FitStatus::Exact);
    assert_eq!(b.fit.as_ref().unwrap().axis, Some((0, 2)));
    assert_eq!(
        node(&b, Family::Axis, 1, "shifted_normalized_side"),
        scalar(1, 1)
    );
    assert_eq!(
        node(&b, Family::Axis, 3, "shifted_normalized_side"),
        scalar(-1, 1)
    );
    assert_eq!(
        node(&b, Family::Axis, 1, "outward_membership"),
        scalar(3, 4)
    );
    assert_eq!(
        node(&b, Family::Axis, 3, "outward_membership"),
        scalar(1, 4)
    );
    assert_eq!(edge(&b, Family::Axis, 1, 3, "axis_progress"), scalar(7, 25));
    assert_eq!(
        edge(&b, Family::Axis, 3, 1, "axis_progress"),
        scalar(-7, 25)
    );
    assert_eq!(
        edge(&b, Family::Axis, 1, 3, "strict_crossing"),
        scalar(1, 1)
    );
    assert_eq!(edge(&b, Family::Axis, 1, 3, "soft_crossing"), scalar(5, 8));
    assert_eq!(edge(&b, Family::Axis, 1, 0, "boundary_touch"), scalar(1, 1));
    assert_eq!(edge(&b, Family::Axis, 0, 2, "on_boundary"), scalar(1, 1));
    assert_eq!(
        node(&b, Family::Axis, 1, "candidate_crossings"),
        scalar(1, 1)
    );
    assert_eq!(node(&b, Family::Axis, 1, "candidate_touches"), scalar(2, 1));
    println!(
        "SOURCE: 3x4 rectangle: lexicographic diameter (0,2); opposite side memberships 3/4,1/4; crossing proxy 5/8"
    );
}

#[test]
fn tunable_imbalance_is_soft_and_bound_to_output() {
    let options = Options::new(r(1, 2)).unwrap();
    let b = compute(
        4,
        &RECTANGLE,
        Direction::Undirected,
        Limits::default(),
        options,
    )
    .unwrap();
    assert_eq!(b.options.imbalance(), r(1, 2));
    assert_eq!(
        node(&b, Family::Axis, 1, "outward_membership"),
        scalar(2, 3)
    );
    assert_eq!(
        node(&b, Family::Axis, 3, "outward_membership"),
        scalar(1, 5)
    );
    assert_eq!(
        node(&b, Family::Axis, 0, "outward_membership"),
        scalar(1, 3)
    );
    assert_eq!(
        node(&b, Family::Axis, 1, "candidate_crossings"),
        scalar(3, 1)
    );
    assert!(Options::new(r(2, 1)).is_none());
    assert!(Options::new(r(-2, 1)).is_none());
    for bias in [r(-1, 1), r(0, 1), r(1, 1)] {
        let x = compute(
            4,
            &RECTANGLE,
            Direction::Undirected,
            Limits::default(),
            Options::new(bias).unwrap(),
        )
        .unwrap();
        for i in 0..4 {
            let Scalar::Rational(p) = node(&x, Family::Axis, i, "outward_membership") else {
                panic!()
            };
            let Scalar::Rational(q) = node(&x, Family::Axis, i, "return_membership") else {
                panic!()
            };
            assert!(p > r(0, 1) && p < r(1, 1));
            assert_eq!(p.add(q).unwrap(), r(1, 1));
        }
    }
    let line = compute(
        3,
        &[0, 2, 5, 2, 0, 3, 5, 3, 0],
        Direction::Undirected,
        Limits::default(),
        options,
    )
    .unwrap();
    assert_eq!(
        edge(&line, Family::Axis, 0, 1, "wrong_way_weighted_progress"),
        scalar(8, 45)
    );
    assert_eq!(
        edge(&line, Family::Axis, 1, 0, "wrong_way_weighted_progress"),
        scalar(2, 45)
    );
    println!("SOURCE: bias=1/2 yields memberships 2/3,1/5,1/3; both directions remain available");
}

#[test]
fn collapsed_duplicate_empty_and_singleton_geometry() {
    let b = bank(3, &[0; 9], Direction::Undirected);
    assert_eq!(b.fit_status, FitStatus::Exact);
    assert_eq!(family(&b, Family::Axis).status, Status::NoAxis);
    assert!(family(&b, Family::Axis).nodes.is_empty());
    assert_eq!(family(&b, Family::Speed).edges.len(), 6);
    for e in &family(&b, Family::Speed).edges {
        assert_eq!(
            value(&e.features, "speed"),
            Scalar::Empty(Empty::ZeroLength)
        );
    }
    for i in 0..3 {
        assert_eq!(node(&b, Family::Turn, i, "defined_turns"), scalar(0, 1));
        assert_eq!(node(&b, Family::Turn, i, "undefined_turns"), scalar(2, 1));
        assert_eq!(
            node(&b, Family::Turn, i, "signed_cosine_squared_mean"),
            Scalar::Empty(Empty::NoSamples)
        );
    }
    let duplicate = bank(3, &[0, 0, 1, 0, 0, 1, 1, 1, 0], Direction::Undirected);
    assert_eq!(pair(&duplicate, 0, 2, 1, "turn_cosine"), root(-1, 1));
    assert_eq!(
        pair(&duplicate, 0, 1, 2, "turn_cosine"),
        Scalar::Empty(Empty::ZeroLength)
    );
    let empty = bank(0, &[], Direction::Undirected);
    assert_eq!(
        empty.fit_status,
        FitStatus::NotApplicable(Unavailable::NoVertices)
    );
    assert!(empty.fit.is_none());
    assert!(
        empty
            .families
            .iter()
            .all(|f| f.nodes.is_empty() && f.edges.is_empty() && f.pairs.is_empty())
    );
    let one = bank(1, &[0], Direction::Undirected);
    assert_eq!(one.fit_status, FitStatus::Exact);
    assert_eq!(
        node(&one, Family::Turn, 0, "signed_cosine_squared_mean"),
        Scalar::Empty(Empty::NoSamples)
    );
    assert_eq!(family(&one, Family::Axis).status, Status::NoAxis);
    println!(
        "SOURCE: zero lengths/empty samples/no axis remain distinct; duplicate points retain defined nonzero-leg turns"
    );
}

#[test]
fn malformed_inputs_refuse_before_geometry() {
    let limits = Limits::default();
    let o = Options::default();
    assert_eq!(
        compute(2, &[0, 1], Direction::Directed, limits, o),
        Err(InputError::Shape)
    );
    assert_eq!(
        compute(2, &[1, 2, 2, 0], Direction::Directed, limits, o),
        Err(InputError::NonzeroDiagonal)
    );
    assert_eq!(
        compute(2, &[0, 1, 2, 0], Direction::Undirected, limits, o),
        Err(InputError::AsymmetricUndirected)
    );
    assert_eq!(
        compute(
            2,
            &[0, 1, 1, 0],
            Direction::Directed,
            Limits {
                max_cities: 1,
                ..limits
            },
            o
        ),
        Err(InputError::SizeLimit)
    );
    assert_eq!(
        compute(
            2,
            &[0, 1, 1, 0],
            Direction::Directed,
            Limits {
                max_values: 3,
                ..limits
            },
            o
        ),
        Err(InputError::SizeLimit)
    );
    assert_eq!(
        compute(
            usize::MAX,
            &[],
            Direction::Directed,
            Limits {
                max_cities: usize::MAX,
                ..limits
            },
            o
        ),
        Err(InputError::CountOverflow)
    );
    assert_eq!(reservations(usize::MAX), None);
    println!("SOURCE: shape, diagonal, direction, size and count overflow controls refused");
}

#[test]
fn reservations_gate_fit_and_each_family() {
    let (fw, fv, w, v) = reservations(2).unwrap();
    let c = [0, 5, 5, 0];
    let opts = Options::default();
    let limits = Limits {
        max_cities: 2,
        max_work: fw + 3 * w,
        max_values: 4 + fv + 3 * v,
    };
    let full = compute(2, &c, Direction::Undirected, limits, opts).unwrap();
    assert_eq!(full.reserved_work, limits.max_work);
    assert_eq!(full.reserved_values, limits.max_values);
    assert!(full.families.iter().all(|f| f.status == Status::Proxy));
    let no_fit = compute(
        2,
        &c,
        Direction::Undirected,
        Limits {
            max_work: fw - 1,
            ..limits
        },
        opts,
    )
    .unwrap();
    assert_eq!(no_fit.fit_status, FitStatus::NotRun(Limit::Work));
    assert_eq!(no_fit.reserved_work, 0);
    assert_eq!(no_fit.reserved_values, 4);
    let no_values = compute(
        2,
        &c,
        Direction::Undirected,
        Limits {
            max_values: 4 + fv - 1,
            ..limits
        },
        opts,
    )
    .unwrap();
    assert_eq!(no_values.fit_status, FitStatus::NotRun(Limit::Values));
    assert!(no_values.fit.is_none());
    let fit_only = compute(
        2,
        &c,
        Direction::Undirected,
        Limits {
            max_work: fw,
            ..limits
        },
        opts,
    )
    .unwrap();
    assert!(
        fit_only
            .families
            .iter()
            .all(|f| f.status == Status::NotRun(Limit::Work))
    );
    let speed_only = compute(
        2,
        &c,
        Direction::Undirected,
        Limits {
            max_values: 4 + fv + v,
            ..limits
        },
        opts,
    )
    .unwrap();
    assert_eq!(speed_only.families[0].status, Status::Proxy);
    assert!(
        speed_only.families[1..]
            .iter()
            .all(|f| f.status == Status::NotRun(Limit::Values)
                && f.nodes.is_empty()
                && f.edges.is_empty()
                && f.pairs.is_empty())
    );
    println!(
        "SOURCE: exact reservation boundaries pass; one-less fit refusals and later-family budget masks are explicit"
    );
}

#[test]
fn arithmetic_failure_is_transactional_and_keeps_reservation() {
    let b = bank(2, &[0, u64::MAX, u64::MAX, 0], Direction::Undirected);
    assert_eq!(b.fit_status, FitStatus::Failed(Failure::ArithmeticOverflow));
    assert!(b.fit.is_none());
    assert!(
        b.families
            .iter()
            .all(|f| f.status == Status::DependencyUnavailable(b.fit_status) && f.edges.is_empty())
    );
    assert_eq!(b.reserved_work, reservations(2).unwrap().0);
    let c = [0, u64::MAX - 1, 0, 0];
    let later = bank(2, &c, Direction::Directed);
    assert_eq!(later.fit_status, FitStatus::Exact);
    let speed = family(&later, Family::Speed);
    assert_eq!(speed.status, Status::Failed(Failure::ArithmeticOverflow));
    assert!(speed.edges.is_empty());
    assert_eq!(family(&later, Family::Turn).status, Status::Proxy);
    assert_eq!(family(&later, Family::Axis).status, Status::Proxy);
    let (fw, fv, w, v) = reservations(2).unwrap();
    assert_eq!(later.reserved_work, fw + 3 * w);
    assert_eq!(later.reserved_values, 4 + fv + 3 * v);
    println!(
        "SOURCE: MAX costs remain finite input; conservative fixed-width failures publish no partial fit/family and retain charges"
    );
}

#[test]
fn relabelling_scaling_and_reversal_controls() {
    let b = bank(3, &TRIANGLE, Direction::Undirected);
    for perm in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut c = vec![0; 9];
        for i in 0..3 {
            for j in 0..3 {
                c[i * 3 + j] = TRIANGLE[perm[i] * 3 + perm[j]];
            }
        }
        let x = bank(3, &c, Direction::Undirected);
        assert_eq!(x.fit_status, FitStatus::Exact);
        for i in 0..3 {
            for j in 0..3 {
                if i == j {
                    continue;
                }
                assert_eq!(
                    edge(&x, Family::Speed, i, j, "speed"),
                    edge(&b, Family::Speed, perm[i], perm[j], "speed")
                );
                for k in 0..3 {
                    if k != i && k != j {
                        assert_eq!(
                            pair(&x, i, j, k, "turn_cosine"),
                            pair(&b, perm[i], perm[j], perm[k], "turn_cosine")
                        );
                        assert_eq!(
                            pair(&x, i, j, k, "turn_cosine"),
                            pair(&x, k, j, i, "turn_cosine")
                        );
                    }
                }
            }
        }
    }
    let doubled: Vec<_> = RECTANGLE.iter().map(|x| x * 2).collect();
    let x = bank(4, &doubled, Direction::Undirected);
    let y = bank(4, &RECTANGLE, Direction::Undirected);
    assert_eq!(family(&x, Family::Turn), family(&y, Family::Turn));
    assert_eq!(family(&x, Family::Axis), family(&y, Family::Axis));
    for i in 0..4 {
        for j in 0..4 {
            if i != j {
                assert_eq!(
                    edge(&x, Family::Speed, i, j, "speed"),
                    edge(&y, Family::Speed, i, j, "speed")
                );
            }
        }
    }
    println!(
        "SOURCE: six triangle relabellings and reversed wedges agree; uniform rectangle scaling preserves dimensionless observations"
    );
}

#[test]
fn registry_schema_and_v0_are_separate_and_stable() {
    assert_eq!(super::super::GEOMETRY_REGISTRY, REGISTRY);
    assert_eq!(REGISTRY.len(), 3);
    let old =
        super::super::compute(3, &TRIANGLE, Direction::Undirected, Limits::default()).unwrap();
    assert_eq!(old.version, 0);
    assert_eq!(old.families.len(), 8);
    assert_eq!(super::super::REGISTRY.len(), 8);
    let b = bank(4, &RECTANGLE, Direction::Undirected);
    assert_eq!(b.version, 1);
    for (i, f) in b.families.iter().enumerate() {
        assert_eq!(f.family, REGISTRY[i].family);
        assert_eq!(REGISTRY[i].fit_dependency, FIT_ID);
        for features in f
            .nodes
            .iter()
            .map(|r| &r.features)
            .chain(f.edges.iter().map(|r| &r.features))
            .chain(f.pairs.iter().map(|r| &r.features))
        {
            let keys: std::collections::BTreeSet<_> = features.iter().map(|x| x.key).collect();
            assert_eq!(keys.len(), features.len());
        }
    }
    assert_eq!(family(&b, Family::Speed).edges.len(), 12);
    assert!(family(&b, Family::Speed).nodes.is_empty());
    assert_eq!(family(&b, Family::Turn).nodes.len(), 4);
    assert_eq!(family(&b, Family::Turn).pairs.len(), 24);
    assert!(family(&b, Family::Turn).edges.is_empty());
    assert_eq!(family(&b, Family::Axis).nodes.len(), 4);
    assert_eq!(family(&b, Family::Axis).edges.len(), 12);
    assert!(family(&b, Family::Axis).pairs.is_empty());
    let r = &family(&b, Family::Speed).edges[0];
    assert_eq!(
        r.features.iter().map(|x| x.key).collect::<Vec<_>>(),
        vec!["original_cost", "fitted_length_squared", "speed"]
    );
    println!(
        "SOURCE: additive registry has three families; original v0 remains eight with version 0; finite row populations and unique keys checked"
    );
}
