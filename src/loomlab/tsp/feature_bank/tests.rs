//! PROPOSED: author controls with fixed small-table expectations; no teacher calls.
use super::*;

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn bank(n: usize, c: &[u64], direction: Direction) -> FeatureBank {
    compute(n, c, direction, Limits::default()).unwrap()
}
fn family(b: &FeatureBank, f: Family) -> &FamilyResult {
    b.families.iter().find(|x| x.family == f).unwrap()
}
fn value(v: &[Feature], key: &str) -> Number {
    v.iter().find(|x| x.key == key).unwrap().number
}
fn node(b: &FeatureBank, f: Family, i: usize, key: &str) -> Number {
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
fn edge(b: &FeatureBank, f: Family, i: usize, j: usize, key: &str) -> Number {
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
fn pair(b: &FeatureBank, f: Family, i: usize, j: usize, k: usize, key: &str) -> Number {
    value(
        &family(b, f)
            .edge_pairs
            .iter()
            .find(|x| x.from == i && x.via == j && x.to == k)
            .unwrap()
            .features,
        key,
    )
}
const LINE: [u64; 9] = [0, 1, 3, 1, 0, 2, 3, 2, 0];
const DIRECTED: [u64; 9] = [0, 2, 10, 4, 0, 3, 1, 8, 0];

#[test]
fn fb_registry_has_unique_fixed_families_and_source_table() {
    let b = bank(3, &LINE, Direction::Undirected);
    assert_eq!(b.version, 0);
    assert_eq!(b.costs, LINE);
    assert_eq!(b.families.len(), 8);
    for (i, desc) in REGISTRY.iter().enumerate() {
        assert_eq!(b.families[i].family, desc.family);
        assert!(
            REGISTRY[..i]
                .iter()
                .all(|x| x.id != desc.id && x.family != desc.family)
        );
        assert!(!desc.definition.is_empty());
    }
}

#[test]
fn fb_raw_hand_checked_line_ranks_gaps_and_wedges() {
    let b = bank(3, &LINE, Direction::Undirected);
    assert_eq!(family(&b, Family::Raw).status, FitStatus::Exact);
    assert_eq!(
        node(&b, Family::Raw, 0, "out_first_gap"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "rank_low"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "alternative_gap_low"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "alternative_gap_high"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        pair(&b, Family::Raw, 0, 1, 2, "turn_cost"),
        Number::Exact(r(3, 1))
    );
    assert_eq!(
        pair(&b, Family::Raw, 0, 1, 2, "detour"),
        Number::Exact(r(0, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 1, "alternative_gap_low"),
        Number::Exact(r(-2, 1))
    );
}

#[test]
fn fb_raw_ties_are_competition_ranks_without_id_tiebreaks() {
    let c = [0, 1, 1, 4, 1, 0, 2, 2, 1, 2, 0, 3, 4, 2, 3, 0];
    let b = bank(4, &c, Direction::Directed);
    assert_eq!(
        edge(&b, Family::Raw, 0, 1, "out_rank"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "out_rank"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 3, "out_rank"),
        Number::Exact(r(3, 1))
    );
    assert_eq!(
        node(&b, Family::Raw, 0, "out_first_gap"),
        Number::Exact(r(0, 1))
    );
}

#[test]
fn fb_directed_raw_channels_preserve_orientation() {
    let b = bank(3, &DIRECTED, Direction::Directed);
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "out_alternative_gap"),
        Number::Exact(r(8, 1))
    );
    assert_eq!(
        edge(&b, Family::Raw, 0, 2, "in_alternative_gap"),
        Number::Exact(r(7, 1))
    );
    assert_eq!(
        edge(&b, Family::Channels, 0, 1, "symmetric"),
        Number::Exact(r(3, 1))
    );
    assert_eq!(
        edge(&b, Family::Channels, 0, 1, "antisymmetric"),
        Number::Exact(r(-1, 1))
    );
    assert_eq!(
        edge(&b, Family::Channels, 0, 2, "symmetric"),
        Number::Exact(r(11, 2))
    );
    assert_eq!(
        edge(&b, Family::Channels, 0, 2, "antisymmetric"),
        Number::Exact(r(9, 2))
    );
    assert_eq!(
        node(&b, Family::Channels, 0, "half_out_minus_in"),
        Number::Exact(r(7, 2))
    );
    assert_eq!(
        pair(&b, Family::Channels, 0, 1, 2, "circulation"),
        Number::Exact(r(-8, 1))
    );
    assert_eq!(
        pair(&b, Family::Channels, 2, 1, 0, "circulation"),
        Number::Exact(r(8, 1))
    );
    for f in [
        Family::Ultrametric,
        Family::FourPoint,
        Family::ClassicalGram,
    ] {
        let x = family(&b, f);
        assert_eq!(
            x.status,
            FitStatus::NotApplicable(Unavailable::AsymmetricTable)
        );
        assert!(x.nodes.is_empty() && x.edges.is_empty() && x.edge_pairs.is_empty());
    }
}

#[test]
fn fb_triangle_defects_hand_checked_directed_and_metric() {
    let b = bank(3, &DIRECTED, Direction::Directed);
    assert_eq!(family(&b, Family::Triangle).status, FitStatus::Proxy);
    assert_eq!(
        pair(&b, Family::Triangle, 0, 1, 2, "positive_defect"),
        Number::Exact(r(5, 1))
    );
    assert_eq!(
        pair(&b, Family::Triangle, 2, 1, 0, "signed_defect"),
        Number::Exact(r(-11, 1))
    );
    assert_eq!(
        node(&b, Family::Triangle, 1, "count"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        node(&b, Family::Triangle, 1, "positive_count"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        node(&b, Family::Triangle, 1, "mean"),
        Number::Exact(r(5, 2))
    );
    assert_eq!(
        edge(&b, Family::Triangle, 0, 2, "max"),
        Number::Exact(r(5, 1))
    );
    let line = bank(3, &LINE, Direction::Undirected);
    for x in &family(&line, Family::Triangle).edges {
        assert_eq!(value(&x.features, "max"), Number::Exact(r(0, 1)));
    }
}

#[test]
fn fb_metric_closure_has_exact_directional_residuals() {
    let b = bank(3, &DIRECTED, Direction::Directed);
    assert_eq!(
        family(&b, Family::MetricClosure).status,
        FitStatus::Approximate {
            max_abs_residual: r(5, 1)
        }
    );
    assert_eq!(
        edge(&b, Family::MetricClosure, 0, 2, "fitted_cost"),
        Number::Exact(r(5, 1))
    );
    assert_eq!(
        edge(&b, Family::MetricClosure, 2, 0, "fitted_cost"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        edge(&b, Family::MetricClosure, 2, 1, "residual"),
        Number::Exact(r(5, 1))
    );
    assert_eq!(
        node(&b, Family::MetricClosure, 0, "out_mean_residual"),
        Number::Exact(r(5, 2))
    );
    assert_eq!(
        pair(&b, Family::MetricClosure, 0, 2, 1, "turn_residual"),
        Number::Exact(r(10, 1))
    );
    assert_eq!(
        family(
            &bank(3, &LINE, Direction::Undirected),
            Family::MetricClosure
        )
        .status,
        FitStatus::Exact
    );
}

#[test]
fn fb_ultrametric_minimax_is_not_additive_closure() {
    let b = bank(3, &LINE, Direction::Undirected);
    assert_eq!(
        family(&b, Family::Ultrametric).status,
        FitStatus::Approximate {
            max_abs_residual: r(1, 1)
        }
    );
    assert_eq!(
        edge(&b, Family::Ultrametric, 0, 2, "fitted_cost"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        edge(&b, Family::MetricClosure, 0, 2, "fitted_cost"),
        Number::Exact(r(3, 1))
    );
    assert_eq!(
        node(&b, Family::Ultrametric, 0, "out_mean_residual"),
        Number::Exact(r(1, 2))
    );
    let c = [0, 2, 5, 2, 0, 5, 5, 5, 0];
    assert_eq!(
        family(&bank(3, &c, Direction::Undirected), Family::Ultrametric).status,
        FitStatus::Exact
    );
}

#[test]
fn fb_four_point_cycle_gap_and_line_tree_zero() {
    let cycle = [0, 1, 2, 1, 1, 0, 1, 2, 2, 1, 0, 1, 1, 2, 1, 0];
    let b = bank(4, &cycle, Direction::Undirected);
    assert_eq!(family(&b, Family::FourPoint).status, FitStatus::Proxy);
    assert_eq!(
        node(&b, Family::FourPoint, 0, "count"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        node(&b, Family::FourPoint, 0, "mean"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        edge(&b, Family::FourPoint, 1, 3, "max"),
        Number::Exact(r(2, 1))
    );
    assert_eq!(
        pair(&b, Family::FourPoint, 0, 2, 1, "mean"),
        Number::Exact(r(2, 1))
    );
    let line = [0, 1, 3, 6, 1, 0, 2, 5, 3, 2, 0, 3, 6, 5, 3, 0];
    assert_eq!(
        node(
            &bank(4, &line, Direction::Undirected),
            Family::FourPoint,
            2,
            "max"
        ),
        Number::Exact(r(0, 1))
    );
}

#[test]
fn fb_gram_exact_line_centering_and_squared_residual() {
    let b = bank(3, &LINE, Direction::Undirected);
    assert_eq!(family(&b, Family::ClassicalGram).status, FitStatus::Exact);
    assert_eq!(
        node(&b, Family::ClassicalGram, 0, "centered_squared_norm"),
        Number::Exact(r(16, 9))
    );
    assert_eq!(
        node(&b, Family::ClassicalGram, 1, "centered_squared_norm"),
        Number::Exact(r(1, 9))
    );
    assert_eq!(
        edge(&b, Family::ClassicalGram, 0, 2, "gram_inner_product"),
        Number::Exact(r(-20, 9))
    );
    assert_eq!(
        edge(&b, Family::ClassicalGram, 0, 2, "squared_length"),
        Number::Exact(r(9, 1))
    );
    assert_eq!(
        edge(&b, Family::ClassicalGram, 0, 2, "squared_residual"),
        Number::Exact(r(0, 1))
    );
    assert_eq!(
        pair(&b, Family::ClassicalGram, 0, 1, 2, "via_leg_inner_product"),
        Number::Exact(r(-2, 1))
    );
}

#[test]
fn fb_failed_gram_fit_has_no_fake_zero_residual() {
    // Nearest rounding of 0, 7/5, 14/5 gives distances 1,1,3.
    let rounded = [0, 1, 3, 1, 0, 1, 3, 1, 0];
    let b = bank(3, &rounded, Direction::Undirected);
    let f = family(&b, Family::ClassicalGram);
    assert_eq!(f.status, FitStatus::Failed(Failure::IndefiniteGram));
    assert!(f.nodes.is_empty() && f.edges.is_empty() && f.edge_pairs.is_empty());
    assert_eq!(family(&b, Family::Raw).status, FitStatus::Exact);
    assert_eq!(
        family(&b, Family::MetricClosure).status,
        FitStatus::Approximate {
            max_abs_residual: r(1, 1)
        }
    );
}

#[test]
fn fb_gram_zero_pivot_distinguishes_duplicate_points_from_indefiniteness() {
    let duplicates = [0, 0, 1, 0, 0, 1, 1, 1, 0];
    assert_eq!(
        family(
            &bank(3, &duplicates, Direction::Undirected),
            Family::ClassicalGram
        )
        .status,
        FitStatus::Exact
    );
    // B00=(2*1^2+2*7^2-10^2)/9=0, but its centered row is nonzero.
    let impossible = [0, 1, 7, 1, 0, 10, 7, 10, 0];
    let b = bank(3, &impossible, Direction::Undirected);
    let f = family(&b, Family::ClassicalGram);
    assert_eq!(f.status, FitStatus::Failed(Failure::IndefiniteGram));
    assert!(f.nodes.is_empty() && f.edges.is_empty() && f.edge_pairs.is_empty());
}

#[test]
fn fb_endpoint_and_reached_node_means_are_hand_checked() {
    let b = bank(3, &DIRECTED, Direction::Directed);
    assert_eq!(
        node(&b, Family::Endpoint, 0, "out_mean"),
        Number::Exact(r(6, 1))
    );
    assert_eq!(
        node(&b, Family::Endpoint, 0, "in_mean"),
        Number::Exact(r(5, 2))
    );
    assert_eq!(
        node(&b, Family::Endpoint, 0, "successors_out_mean"),
        Number::Exact(r(4, 1))
    );
    assert_eq!(
        node(&b, Family::Endpoint, 0, "predecessors_in_mean"),
        Number::Exact(r(23, 4))
    );
    assert_eq!(
        edge(&b, Family::Endpoint, 0, 2, "target_in_mean"),
        Number::Exact(r(13, 2))
    );
    assert_eq!(
        pair(&b, Family::Endpoint, 0, 1, 2, "outer_mean_disparity"),
        Number::Exact(r(1, 2))
    );
    assert_eq!(
        pair(&b, Family::Endpoint, 0, 1, 2, "middle_out_minus_in"),
        Number::Exact(r(-3, 2))
    );
    let line = bank(3, &LINE, Direction::Undirected);
    assert_eq!(
        node(&line, Family::Endpoint, 1, "successors_out_mean"),
        Number::Exact(r(9, 4))
    );
    assert_eq!(
        edge(&line, Family::Endpoint, 0, 1, "endpoint_mean_low"),
        Number::Exact(r(3, 2))
    );
}

#[test]
fn fb_degenerate_sizes_keep_empty_samples_distinct_from_zero() {
    let empty = bank(0, &[], Direction::Undirected);
    assert_eq!(
        family(&empty, Family::ClassicalGram).status,
        FitStatus::NotApplicable(Unavailable::NoVertices)
    );
    assert!(
        empty
            .families
            .iter()
            .all(|f| f.nodes.is_empty() && f.edges.is_empty() && f.edge_pairs.is_empty())
    );
    let one = bank(1, &[0], Direction::Directed);
    assert_eq!(
        node(&one, Family::Raw, 0, "out_degree"),
        Number::Exact(r(0, 1))
    );
    assert_eq!(
        node(&one, Family::Endpoint, 0, "out_mean"),
        Number::EmptySample
    );
    assert_eq!(family(&one, Family::ClassicalGram).status, FitStatus::Exact);
    let two = bank(2, &[0, 7, 7, 0], Direction::Undirected);
    assert_eq!(
        edge(&two, Family::Raw, 0, 1, "alternative_gap_low"),
        Number::EmptySample
    );
    assert_eq!(
        edge(&two, Family::Triangle, 0, 1, "count"),
        Number::Exact(r(0, 1))
    );
    assert_eq!(
        edge(&two, Family::Triangle, 0, 1, "max"),
        Number::EmptySample
    );
    assert_eq!(
        edge(&two, Family::FourPoint, 0, 1, "mean"),
        Number::EmptySample
    );
    assert!(two.families.iter().all(|f| f.edge_pairs.is_empty()));
}

#[test]
fn fb_zero_costs_are_pseudometric_data_not_missing_arcs() {
    let b = bank(3, &[0; 9], Direction::Undirected);
    for f in [
        Family::MetricClosure,
        Family::Ultrametric,
        Family::ClassicalGram,
    ] {
        assert_eq!(family(&b, f).status, FitStatus::Exact);
    }
    assert_eq!(edge(&b, Family::Raw, 0, 1, "cost"), Number::Exact(r(0, 1)));
    assert_eq!(
        edge(&b, Family::Raw, 0, 1, "rank_low"),
        Number::Exact(r(1, 1))
    );
    assert_eq!(
        node(&b, Family::Endpoint, 0, "out_mean"),
        Number::Exact(r(0, 1))
    );
    assert_eq!(node(&b, Family::FourPoint, 0, "mean"), Number::EmptySample);
}

#[test]
fn fb_maximum_finite_cost_is_retained_and_gram_overflow_is_unknown() {
    let m = u64::MAX;
    let b = bank(2, &[0, m, m, 0], Direction::Undirected);
    assert_eq!(
        edge(&b, Family::Raw, 0, 1, "cost"),
        Number::Exact(r(i128::from(m), 1))
    );
    assert_eq!(
        edge(&b, Family::Channels, 0, 1, "symmetric"),
        Number::Exact(r(i128::from(m), 1))
    );
    assert_eq!(
        edge(&b, Family::MetricClosure, 0, 1, "fitted_cost"),
        Number::Exact(r(i128::from(m), 1))
    );
    assert_eq!(
        family(&b, Family::ClassicalGram).status,
        FitStatus::Failed(Failure::ArithmeticOverflow)
    );
    assert!(family(&b, Family::ClassicalGram).edges.is_empty());
}

#[test]
fn fb_input_errors_precede_optional_families() {
    let l = Limits::default();
    assert_eq!(
        compute(2, &[0, 1, 1], Direction::Undirected, l),
        Err(InputError::Shape)
    );
    assert_eq!(
        compute(2, &[1, 1, 1, 0], Direction::Undirected, l),
        Err(InputError::NonzeroDiagonal)
    );
    assert_eq!(
        compute(2, &[0, 1, 2, 0], Direction::Undirected, l),
        Err(InputError::AsymmetricUndirected)
    );
    assert_eq!(
        compute(3, &LINE, Direction::Directed, Limits { max_cities: 2, ..l }),
        Err(InputError::SizeLimit)
    );
    assert_eq!(
        compute(
            usize::MAX,
            &[],
            Direction::Directed,
            Limits {
                max_cities: usize::MAX,
                ..l
            }
        ),
        Err(InputError::CountOverflow)
    );
}

#[test]
fn fb_work_and_value_limits_return_unfinished_status_without_rows() {
    for (limits, why) in [
        (
            Limits {
                max_work: 0,
                ..Limits::default()
            },
            Limit::Work,
        ),
        (
            Limits {
                max_values: 9,
                ..Limits::default()
            },
            Limit::Values,
        ),
    ] {
        let b = compute(3, &LINE, Direction::Undirected, limits).unwrap();
        assert_eq!(b.costs, LINE);
        for f in &b.families {
            assert_eq!(f.status, FitStatus::NotRun(why));
            assert!(f.nodes.is_empty() && f.edges.is_empty() && f.edge_pairs.is_empty());
        }
        assert_eq!(b.reserved_values, 9);
        assert_eq!(b.reserved_work, 0);
    }
}

#[test]
fn fb_limits_are_aggregate_in_registry_order() {
    let (work, values) = reservation(3, Family::Raw).unwrap();
    let b = compute(
        3,
        &LINE,
        Direction::Undirected,
        Limits {
            max_work: work,
            max_values: 9 + values,
            ..Limits::default()
        },
    )
    .unwrap();
    assert_eq!(family(&b, Family::Raw).status, FitStatus::Exact);
    assert!(
        b.families[1..]
            .iter()
            .all(|x| x.status == FitStatus::NotRun(Limit::Work))
    );
    assert_eq!(b.reserved_work, work);
    assert_eq!(b.reserved_values, 9 + values);
}

fn assert_permutation(c: &[u64], n: usize, p: &[usize], direction: Direction) {
    let old = bank(n, c, direction);
    let renamed: Vec<_> = (0..n)
        .flat_map(|i| (0..n).map(move |j| c[p[i] * n + p[j]]))
        .collect();
    let new = bank(n, &renamed, direction);
    for fresh in &new.families {
        let original = family(&old, fresh.family);
        assert_eq!(fresh.status, original.status);
        for row in &fresh.nodes {
            assert_eq!(
                row.features,
                original
                    .nodes
                    .iter()
                    .find(|x| x.node == p[row.node])
                    .unwrap()
                    .features
            );
        }
        for row in &fresh.edges {
            assert_eq!(
                row.features,
                original
                    .edges
                    .iter()
                    .find(|x| x.from == p[row.from] && x.to == p[row.to])
                    .unwrap()
                    .features
            );
        }
        for row in &fresh.edge_pairs {
            assert_eq!(
                row.features,
                original
                    .edge_pairs
                    .iter()
                    .find(|x| x.from == p[row.from] && x.via == p[row.via] && x.to == p[row.to])
                    .unwrap()
                    .features
            );
        }
    }
}

#[test]
fn fb_relabelling_covariance_and_undirected_reversal() {
    assert_permutation(&DIRECTED, 3, &[2, 0, 1], Direction::Directed);
    assert_permutation(&LINE, 3, &[2, 0, 1], Direction::Undirected);
    let c = [0, 1, 2, 1, 1, 0, 1, 2, 2, 1, 0, 1, 1, 2, 1, 0];
    assert_permutation(&c, 4, &[2, 0, 3, 1], Direction::Undirected);
    let b = bank(3, &LINE, Direction::Undirected);
    for f in &b.families {
        for row in &f.edges {
            assert_eq!(
                row.features,
                f.edges
                    .iter()
                    .find(|x| x.from == row.to && x.to == row.from)
                    .unwrap()
                    .features
            );
        }
        for row in &f.edge_pairs {
            assert_eq!(
                row.features,
                f.edge_pairs
                    .iter()
                    .find(|x| x.from == row.to && x.via == row.via && x.to == row.from)
                    .unwrap()
                    .features
            );
        }
    }
}

#[test]
fn fb_rational_comparison_cancellation_and_overflow_are_exact() {
    let m = i128::MAX;
    assert!(r(m, m - 1) > r(m - 1, m));
    assert!(r(-m, m - 1) < r(-m + 1, m));
    assert!(r(i128::MIN, 1) < r(-m, 1));
    assert_eq!(r(2, 4), r(1, 2));
    assert_eq!(r(0, 7), Rational::ZERO);
    assert_eq!(r(m, 3).mul(r(3, m)).unwrap(), r(1, 1));
    assert_eq!(r(1, 6).add(r(1, 3)).unwrap(), r(1, 2));
    assert_eq!(r(5, 6).sub(r(3, 2)).unwrap(), r(-2, 3));
    assert_eq!(r(3, 4).div(r(-9, 2)).unwrap(), r(-1, 6));
    assert_eq!(r(m, 1).add(r(1, 1)), Err(Failure::ArithmeticOverflow));
    assert_eq!(r(i128::MIN, 1).abs(), Err(Failure::ArithmeticOverflow));
    assert_eq!(
        r(1, 1).div(Rational::ZERO),
        Err(Failure::ArithmeticOverflow)
    );
    assert!(Rational::new(1, 0).is_none());
    assert!(Rational::new(1, -1).is_none());
}
