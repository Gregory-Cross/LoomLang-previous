use super::*;
use std::collections::BTreeSet;

fn config() -> FitConfig {
    FitConfig {
        target: Target::AnyOptimalTour,
        scaling: Scaling::TrainingStandardDeviation,
        observation_weighting: ObservationWeighting::EachEdge,
        l2: 0.00001,
        positive_weight: 1.0,
        negative_weight: 1.0,
        max_iterations: 10_000,
        gradient_tolerance: 1e-9,
        max_terms: 32,
    }
}

fn edge(base: &str, instance: &str, index: usize) -> EdgeRow {
    EdgeRow {
        base_instance: base.into(),
        instance: instance.into(),
        from: 0,
        to: index as u32 + 1,
    }
}

fn all_train(data: &Dataset) -> SplitPlan {
    SplitPlan::new(
        data,
        data.rows()
            .iter()
            .map(|r| r.base_instance.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|b| (b, "train".into()))
            .collect(),
    )
    .unwrap()
}

fn interaction() -> Interaction {
    Interaction {
        name: "x_by_y".into(),
        left: "x".into(),
        right: "y".into(),
    }
}

// PROPOSED: Nine fixed design points, repeated binary outcomes with frequency
// nearest to logistic(0.25 + 0.9*x - 0.7*y + 0.5*x*y). No random draws or teacher.
fn synthetic(repetitions: usize) -> Dataset {
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    for x in [-1.0, 0.0, 1.0] {
        for y in [-1.0, 0.0, 1.0] {
            let positive = (sigmoid(0.25 + 0.9 * x - 0.7 * y + 0.5 * x * y) * repetitions as f64)
                .round() as usize;
            for i in 0..repetitions {
                rows.push(edge("base", "graph", rows.len()));
                values.extend([x, y]);
                labels.push(if i < positive {
                    EdgeLabel::Some
                } else {
                    EdgeLabel::No
                });
            }
        }
    }
    Dataset::new(vec!["x".into(), "y".into()], rows, values, labels).unwrap()
}

fn trained() -> FitResult {
    let data = synthetic(60);
    fit(
        &data,
        &all_train(&data),
        "train",
        &[interaction()],
        &config(),
    )
    .unwrap()
}

#[test]
fn q0001_recovers_known_coefficients() {
    let data = synthetic(1000);
    let result = fit(
        &data,
        &all_train(&data),
        "train",
        &[interaction()],
        &config(),
    )
    .unwrap();
    assert!(result.report.converged, "{:?}", result.report);
    assert!((result.model.raw_intercept().unwrap() - 0.25).abs() < 0.01);
    for (term, expected) in result
        .model
        .coefficient_table()
        .unwrap()
        .iter()
        .zip([0.9, -0.7, 0.5])
    {
        assert!((term.raw_weight - expected).abs() < 0.02, "{term:?}");
    }
    assert!(result.report.final_objective < result.report.initial_objective);
}

#[test]
fn q0001_deterministic_fit_and_exact_text_roundtrip() {
    let first = trained();
    let second = trained();
    assert_eq!(first, second);
    let text = first.model.to_text();
    assert_eq!(text, second.model.to_text());
    let restored = Model::from_text(
        &text,
        ImportLimits {
            max_bytes: text.len(),
            max_terms: 3,
        },
    )
    .unwrap();
    assert_eq!(restored.to_text(), text);
    assert_eq!(restored, first.model);
    for input in [[-2.0, 0.1], [0.0, 0.0], [0.4, 3.0]] {
        assert_eq!(
            restored
                .score_row(restored.columns(), &input)
                .unwrap()
                .to_bits(),
            first
                .model
                .score_row(first.model.columns(), &input)
                .unwrap()
                .to_bits()
        );
    }
}

#[test]
fn q0001_whole_base_splits_include_siblings() {
    let mut rows = Vec::new();
    for base in ["a", "b", "c", "d", "e", "f"] {
        for sibling in ["original", "permuted"] {
            for i in 0..3 {
                rows.push(edge(base, &format!("{base}_{sibling}"), i));
            }
        }
    }
    let data = Dataset::new(
        vec!["x".into()],
        rows.clone(),
        vec![0.0; rows.len()],
        vec![EdgeLabel::Unknown; rows.len()],
    )
    .unwrap();
    let partitions = vec!["train".into(), "calibration".into(), "test".into()];
    let plan = SplitPlan::balanced(&data, &partitions, 123).unwrap();
    let mut bases_seen = BTreeSet::new();
    for p in &partitions {
        let indices = plan.row_indices(&data, p).unwrap();
        assert_eq!(indices.len(), 12);
        let bases: BTreeSet<_> = indices
            .iter()
            .map(|&i| &data.rows()[i].base_instance)
            .collect();
        for b in bases {
            assert!(bases_seen.insert(b));
        }
    }
    rows.reverse();
    let reversed = Dataset::new(
        vec!["x".into()],
        rows.clone(),
        vec![0.0; rows.len()],
        vec![EdgeLabel::Unknown; rows.len()],
    )
    .unwrap();
    assert_eq!(
        plan,
        SplitPlan::balanced(&reversed, &partitions, 123).unwrap()
    );
    let mut bad: Vec<_> = plan
        .assignments()
        .iter()
        .map(|(a, b)| (a.clone(), b.clone()))
        .collect();
    bad.push(("a".into(), "test".into()));
    assert!(SplitPlan::new(&data, bad).is_err());
    assert!(SplitPlan::new(&data, vec![("a".into(), "train".into())]).is_err());
    assert!(plan.row_indices(&data, "missing").is_err());
}

#[test]
fn q0001_unknown_and_heldout_rows_never_fit_scales() {
    let data = synthetic(40);
    let mut settings = config();
    settings.observation_weighting = ObservationWeighting::EqualBaseInstance;
    let baseline = fit(
        &data,
        &all_train(&data),
        "train",
        &[interaction()],
        &settings,
    )
    .unwrap();
    let mut rows = data.rows().to_vec();
    let mut values = data.values().to_vec();
    let mut labels = data.labels().to_vec();
    for (base, label) in [("unknown", EdgeLabel::Unknown), ("holdout", EdgeLabel::All)] {
        rows.push(edge(base, base, 0));
        values.extend([1e300, -1e300]); // Would overflow a product if expanded.
        labels.push(label);
    }
    let extra = Dataset::new(data.columns().to_vec(), rows, values, labels).unwrap();
    let plan = SplitPlan::new(
        &extra,
        vec![
            ("base".into(), "train".into()),
            ("unknown".into(), "train".into()),
            ("holdout".into(), "test".into()),
        ],
    )
    .unwrap();
    let result = fit(&extra, &plan, "train", &[interaction()], &settings).unwrap();
    assert_eq!(result.model.to_text(), baseline.model.to_text());
    assert_eq!(result.report.excluded_unknown_rows, 1);
    assert_eq!(result.report.training_bases_with_known_rows, 1);
    assert_eq!(result.report.training_rows, data.rows().len());
}

#[test]
fn q0001_interactions_are_named_raw_products() {
    let columns = vec!["a".into(), "b".into()];
    let terms = vec![
        Interaction {
            name: "ab".into(),
            left: "a".into(),
            right: "b".into(),
        },
        Interaction {
            name: "aa".into(),
            left: "a".into(),
            right: "a".into(),
        },
    ];
    let products = super::data::resolve_interactions(&columns, &terms).unwrap();
    assert_eq!(
        super::data::expand(&[-2.0, 3.0], &products).unwrap(),
        vec![-2.0, 3.0, -6.0, 4.0]
    );
    let mut repeated = terms.clone();
    repeated.push(Interaction {
        name: "ba".into(),
        left: "b".into(),
        right: "a".into(),
    });
    assert!(super::data::resolve_interactions(&columns, &repeated).is_err());
    let nested = [Interaction {
        name: "nested".into(),
        left: "ab".into(),
        right: "a".into(),
    }];
    assert!(super::data::resolve_interactions(&columns, &nested).is_err());
    assert!(super::data::expand(&[f64::MAX, 2.0], &products).is_err());
}

#[test]
fn q0001_regularization_path_shrinks_slopes() {
    let data = synthetic(80);
    let mut previous_norm = f64::INFINITY;
    for l2 in [0.00001, 0.01, 0.1, 1.0] {
        let settings = FitConfig { l2, ..config() };
        let result = fit(
            &data,
            &all_train(&data),
            "train",
            &[interaction()],
            &settings,
        )
        .unwrap();
        assert!(result.report.converged, "{:?}", result.report);
        let norm: f64 = result
            .model
            .standardized_coefficients()
            .iter()
            .map(|x| x * x)
            .sum();
        assert!(norm < previous_norm);
        previous_norm = norm;
        assert!(result.report.final_objective <= result.report.initial_objective);
    }
}

#[test]
fn q0001_class_weights_and_constant_column() {
    let rows: Vec<_> = (0..10).map(|i| edge("b", "g", i)).collect();
    let mut labels = vec![EdgeLabel::No; 10];
    labels[0] = EdgeLabel::All;
    let data = Dataset::new(vec!["constant".into()], rows, vec![7.0; 10], labels).unwrap();
    let ordinary = fit(&data, &all_train(&data), "train", &[], &config()).unwrap();
    let weighted = fit(
        &data,
        &all_train(&data),
        "train",
        &[],
        &FitConfig {
            positive_weight: 9.0,
            ..config()
        },
    )
    .unwrap();
    assert!(ordinary.report.converged && weighted.report.converged);
    assert!((ordinary.model.score_row(data.columns(), &[7.0]).unwrap() - 0.1).abs() < 1e-7);
    assert!((weighted.model.score_row(data.columns(), &[7.0]).unwrap() - 0.5).abs() < 1e-7);
    assert_eq!(weighted.model.means(), &[7.0]);
    assert_eq!(weighted.model.scales(), &[1.0]);
    assert_eq!(weighted.model.standardized_coefficients(), &[0.0]);
}

#[test]
fn q0001_equal_base_weighting_balances_different_edge_counts() {
    let mut rows: Vec<_> = (0..9).map(|i| edge("a", "ga", i)).collect();
    rows.push(edge("b", "gb", 0));
    let mut labels = vec![EdgeLabel::No; 9];
    labels.push(EdgeLabel::All);
    let data = Dataset::new(vec!["constant".into()], rows, vec![1.0; 10], labels).unwrap();
    let result = fit(
        &data,
        &all_train(&data),
        "train",
        &[],
        &FitConfig {
            observation_weighting: ObservationWeighting::EqualBaseInstance,
            ..config()
        },
    )
    .unwrap();
    assert!((result.model.score_row(data.columns(), &[1.0]).unwrap() - 0.5).abs() < 1e-7);
    assert_eq!(result.report.training_bases_with_known_rows, 2);
}

#[test]
fn q0001_support_targets_keep_optional_edges_distinct() {
    assert_eq!(Target::AnyOptimalTour.response(EdgeLabel::Some), Some(1.0));
    assert_eq!(
        Target::EveryOptimalTour.response(EdgeLabel::Some),
        Some(0.0)
    );
    for target in [Target::AnyOptimalTour, Target::EveryOptimalTour] {
        assert_eq!(target.response(EdgeLabel::All), Some(1.0));
        assert_eq!(target.response(EdgeLabel::No), Some(0.0));
        assert_eq!(target.response(EdgeLabel::Unknown), None);
    }
    let rows = (0..4).map(|i| edge("b", "g", i)).collect();
    let data = Dataset::new(
        vec!["constant".into()],
        rows,
        vec![0.0; 4],
        vec![
            EdgeLabel::All,
            EdgeLabel::Some,
            EdgeLabel::No,
            EdgeLabel::Unknown,
        ],
    )
    .unwrap();
    for (target, expected) in [
        (Target::AnyOptimalTour, 2.0 / 3.0),
        (Target::EveryOptimalTour, 1.0 / 3.0),
    ] {
        let result = fit(
            &data,
            &all_train(&data),
            "train",
            &[],
            &FitConfig { target, ..config() },
        )
        .unwrap();
        assert!((result.model.score_row(data.columns(), &[0.0]).unwrap() - expected).abs() < 1e-7);
        assert_eq!(result.report.excluded_unknown_rows, 1);
    }
}

#[test]
fn q0001_scoring_preserves_arc_identity_and_checks_schema() {
    let model = trained().model;
    let rows = vec![
        EdgeRow {
            base_instance: "b".into(),
            instance: "g".into(),
            from: 1,
            to: 2,
        },
        EdgeRow {
            base_instance: "b".into(),
            instance: "g".into(),
            from: 2,
            to: 1,
        },
    ];
    let scores = model
        .score_edges(model.columns(), &rows, &[0.5, 0.0, -0.5, 0.0])
        .unwrap();
    assert_eq!(
        scores.iter().map(|s| s.edge.clone()).collect::<Vec<_>>(),
        rows
    );
    assert!(scores[0].score > scores[1].score);
    assert!(
        model
            .score_edges(&["y".into(), "x".into()], &rows, &[0.5, 0.0, -0.5, 0.0])
            .is_err()
    );
    assert!(model.score_row(model.columns(), &[f64::NAN, 0.0]).is_err());
    assert!(model.score_row(model.columns(), &[1e300, 1e300]).is_err());
    assert!(model.score_edges(model.columns(), &rows, &[0.0]).is_err());
}

#[test]
fn q0001_import_rejects_corruption_and_bounds() {
    let text = trained().model.to_text();
    let limits = ImportLimits {
        max_bytes: text.len() + 100,
        max_terms: 32,
    };
    for bad in [
        text.replace("SRE_MODEL_V0", "SRE_MODEL_V9"),
        text.clone() + "end\n",
        text.replace("columns\t2", "columns\t999999999999999999999999999999"),
        text.replace("feature\ty", "feature\tx"),
        text.replace("interactions\t1", "interactions\t2"),
        text.replace(
            "positive_weight\t3ff0000000000000",
            "positive_weight\t7ff0000000000000",
        ),
        text.replace("gradient_tolerance\t", "wrong\t"),
    ] {
        assert!(Model::from_text(&bad, limits).is_err(), "{bad}");
    }
    for end in 0..text.len() {
        assert!(Model::from_text(&text[..end], limits).is_err());
    }
    assert!(
        Model::from_text(
            &text,
            ImportLimits {
                max_bytes: text.len() - 1,
                max_terms: 32
            }
        )
        .is_err()
    );
    assert!(
        Model::from_text(
            &text,
            ImportLimits {
                max_bytes: text.len(),
                max_terms: 2
            }
        )
        .is_err()
    );
    let mut lines: Vec<_> = text.lines().map(str::to_string).collect();
    let term = lines.iter_mut().find(|l| l.starts_with("term\t")).unwrap();
    let mut fields: Vec<_> = term.split('\t').map(str::to_string).collect();
    fields[2] = "0000000000000000".into();
    *term = fields.join("\t");
    assert!(Model::from_text(&(lines.join("\n") + "\n"), limits).is_err());
}

#[test]
fn q0001_invalid_data_settings_and_missing_classes_fail() {
    assert!(Dataset::new(vec!["x".into(), "x".into()], vec![], vec![], vec![]).is_err());
    assert!(
        Dataset::new(
            vec!["x".into()],
            vec![edge("b", "g", 0)],
            vec![f64::INFINITY],
            vec![EdgeLabel::All]
        )
        .is_err()
    );
    assert!(
        Dataset::new(
            vec!["x".into()],
            vec![edge("b", "g", 0); 2],
            vec![1.0; 2],
            vec![EdgeLabel::All; 2]
        )
        .is_err()
    );
    let data = synthetic(10);
    for settings in [
        FitConfig {
            l2: -1.0,
            ..config()
        },
        FitConfig {
            positive_weight: 0.0,
            ..config()
        },
        FitConfig {
            gradient_tolerance: f64::NAN,
            ..config()
        },
        FitConfig {
            max_terms: 1,
            ..config()
        },
        FitConfig {
            max_iterations: 0,
            ..config()
        },
    ] {
        assert!(
            fit(
                &data,
                &all_train(&data),
                "train",
                &[interaction()],
                &settings
            )
            .is_err()
        );
    }
    for (label, expected) in [
        (EdgeLabel::Unknown, ModelError::NoTrainingRows),
        (EdgeLabel::All, ModelError::MissingClass),
    ] {
        let data = Dataset::new(
            vec!["x".into()],
            vec![edge("b", "g", 0)],
            vec![1.0],
            vec![label],
        )
        .unwrap();
        assert_eq!(
            fit(&data, &all_train(&data), "train", &[], &config()).unwrap_err(),
            expected
        );
    }
}

#[test]
fn q0001_iteration_limit_reports_nonconvergence() {
    let data = synthetic(10);
    let result = fit(
        &data,
        &all_train(&data),
        "train",
        &[interaction()],
        &FitConfig {
            max_iterations: 1,
            gradient_tolerance: 1e-15,
            ..config()
        },
    )
    .unwrap();
    assert_eq!(result.report.iterations, 1);
    assert!(!result.report.converged);
    assert!(result.report.final_objective < result.report.initial_objective);
}

#[test]
fn q0001_raw_coefficients_reproduce_scores_without_standardization() {
    let model = trained().model;
    let weights = model.coefficient_table().unwrap();
    for (x, y) in [(-0.2, 1.0), (2.0, 0.5), (0.0, 0.0)] {
        let raw = model.raw_intercept().unwrap()
            + weights[0].raw_weight * x
            + weights[1].raw_weight * y
            + weights[2].raw_weight * x * y;
        assert!((sigmoid(raw) - model.score_row(model.columns(), &[x, y]).unwrap()).abs() < 1e-14);
    }
    assert!(
        model
            .coefficient_report()
            .unwrap()
            .contains("x_by_y = x * y")
    );
    let data = synthetic(20);
    let plain = fit(
        &data,
        &all_train(&data),
        "train",
        &[],
        &FitConfig {
            scaling: Scaling::None,
            ..config()
        },
    )
    .unwrap();
    assert_eq!(plain.model.means(), &[0.0, 0.0]);
    assert_eq!(plain.model.scales(), &[1.0, 1.0]);
}
