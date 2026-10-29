//! SOURCE: Author-owned synthetic qualification controls, never study outcomes.
use super::fit_control::*;
use super::preprocess::*;
use super::*;
use std::time::Duration;

fn binding() -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: "a".repeat(64),
        registry_sha256: "b".repeat(64),
        manifest_sha256: "c".repeat(64),
        source_sha256: "d".repeat(64),
        fold: "fold0".into(),
    }
}
fn required(name: &str) -> FeatureColumn {
    FeatureColumn {
        name: name.into(),
        group: "RAW".into(),
        kind: FeatureKind::Required,
    }
}
fn bases() -> Vec<PrimaryBase> {
    include_str!("g08_06_population_ids.txt")
        .lines()
        .take(2)
        .map(|id| PrimaryBase {
            base_instance: id.into(),
            instance: id.into(),
            vertices: 3,
        })
        .collect()
}
fn rows(manifest: &[PrimaryBase]) -> Vec<EdgeRow> {
    manifest
        .iter()
        .flat_map(|b| {
            (0..b.vertices).flat_map(move |u| {
                (u + 1..b.vertices).map(move |v| EdgeRow {
                    base_instance: b.base_instance.clone(),
                    instance: b.instance.clone(),
                    from: u,
                    to: v,
                })
            })
        })
        .collect()
}
fn small() -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    let manifest = bases();
    let data = MaskedDataset::new(
        vec![required("x")],
        rows(&manifest),
        vec![
            Some(-1.0),
            Some(0.0),
            Some(1.0),
            Some(-1.0),
            Some(0.0),
            Some(1.0),
        ],
    )
    .unwrap();
    (
        data,
        vec![
            EdgeLabel::No,
            EdgeLabel::Some,
            EdgeLabel::All,
            EdgeLabel::No,
            EdgeLabel::Some,
            EdgeLabel::All,
        ],
        manifest,
    )
}
fn config() -> FitConfig {
    FitConfig {
        target: Target::AnyOptimalTour,
        scaling: Scaling::None,
        observation_weighting: ObservationWeighting::EqualBaseInstance,
        l2: 1.0,
        positive_weight: 1.0,
        negative_weight: 1.0,
        max_iterations: 10_000,
        gradient_tolerance: 1e-7,
        max_terms: 8,
    }
}
fn dense(values: Vec<f64>) -> (Dataset, SplitPlan) {
    let d = Dataset::new(
        vec!["x".into()],
        vec![
            EdgeRow {
                base_instance: "fixture|a".into(),
                instance: "fixture|a".into(),
                from: 0,
                to: 1,
            },
            EdgeRow {
                base_instance: "fixture|b".into(),
                instance: "fixture|b".into(),
                from: 0,
                to: 1,
            },
        ],
        values,
        vec![EdgeLabel::No, EdgeLabel::All],
    )
    .unwrap();
    let split = SplitPlan::new(
        &d,
        vec![
            ("fixture|a".into(), "train".into()),
            ("fixture|b".into(), "train".into()),
        ],
    )
    .unwrap();
    (d, split)
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-10, "{a} != {b}");
}

#[test]
#[allow(non_snake_case)] // SOURCE: Preserve the exact dispatched selection name.
fn g08_06_all_680_population_IDs_roundtrip() {
    // SOURCE: Frozen metadata strings only; all labels UNKNOWN, no graph costs.
    let ids: Vec<_> = include_str!("g08_06_population_ids.txt").lines().collect();
    assert_eq!(ids.len(), 680);
    let r: Vec<_> = ids
        .iter()
        .map(|id| EdgeRow {
            base_instance: (*id).into(),
            instance: (*id).into(),
            from: 0,
            to: 1,
        })
        .collect();
    let d = Dataset::new(
        vec!["x".into()],
        r.clone(),
        vec![0.0; 680],
        vec![EdgeLabel::Unknown; 680],
    )
    .unwrap();
    assert_eq!(d.rows(), r);
    let split = SplitPlan::new(
        &d,
        ids.iter()
            .map(|id| ((*id).into(), "metadata".into()))
            .collect(),
    )
    .unwrap();
    let mut expected = ids.clone();
    expected.sort();
    assert_eq!(
        split
            .assignments()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        expected
    );
    assert!(
        ids.iter()
            .all(|id| id.starts_with("SRE-EVAL-0035-v1|") && super::valid_identity(id))
    );
    // SOURCE: Exercise the primary-manifest path with the same opaque IDs and
    // synthetic two-vertex records, not their registered n or study features.
    let manifest: Vec<_> = ids
        .iter()
        .map(|id| PrimaryBase {
            base_instance: (*id).into(),
            instance: (*id).into(),
            vertices: 2,
        })
        .collect();
    let masked = MaskedDataset::new(
        vec![required("x")],
        r,
        (0..680).map(|i| Some((i % 2) as f64)).collect(),
    )
    .unwrap();
    let p = FrozenPreprocessor::fit(&masked, &manifest, &[], binding(), 8).unwrap();
    let restored = FrozenPreprocessor::from_snapshot(p.snapshot(), 8).unwrap();
    assert_eq!(p, restored);
    assert_eq!(p.snapshot().training_bases, 680);
}

#[test]
fn g08_06_feature_names_stay_strict() {
    for bad in ["x|y", "x y", "x\t", "x\n", "x\r", "\u{e9}", "x/../y"] {
        assert!(!super::valid_name(bad));
        assert!(Dataset::new(vec![bad.into()], vec![], vec![], vec![]).is_err());
    }
    assert!(super::valid_identity(&"|".repeat(256)));
    assert!(!super::valid_identity(&"a".repeat(257)));
    for bad in ["", "a b", "a\0b", "a\tb", "a\rb", "a\nb", "\u{e9}", "a/b"] {
        assert!(!super::valid_identity(bad));
    }
    let (d, split) = dense(vec![-1.0, 1.0]);
    let bad = Interaction {
        name: "x|x".into(),
        left: "x".into(),
        right: "x".into(),
    };
    assert!(fit(&d, &split, "train", &[bad], &config()).is_err());
    assert!(
        SplitPlan::new(
            &d,
            vec![
                ("fixture|a".into(), "fold|0".into()),
                ("fixture|b".into(), "fold|0".into())
            ]
        )
        .is_err()
    );
}

#[test]
fn g08_06_primary_complete_known_no_siblings() {
    let (data, labels, manifest) = small();
    assert!(PreparedFit::fit(&data, &labels, &manifest, &[], binding(), 1.0, 8).is_ok());
    let missing = MaskedDataset::new(
        data.features().to_vec(),
        data.rows()[1..].to_vec(),
        (1..data.rows().len())
            .flat_map(|i| data.row_values(i).unwrap().to_vec())
            .collect(),
    )
    .unwrap();
    assert!(PreparedFit::fit(&missing, &labels[1..], &manifest, &[], binding(), 1.0, 8).is_err());
    let mut unknown = labels.clone();
    unknown[0] = EdgeLabel::Unknown;
    assert!(PreparedFit::fit(&data, &unknown, &manifest, &[], binding(), 1.0, 8).is_err());
    let mut sibling_rows = data.rows().to_vec();
    sibling_rows[0].instance.push_str("|sibling");
    let sibling = MaskedDataset::new(
        data.features().to_vec(),
        sibling_rows,
        (0..data.rows().len())
            .flat_map(|i| data.row_values(i).unwrap().to_vec())
            .collect(),
    )
    .unwrap();
    assert!(PreparedFit::fit(&sibling, &labels, &manifest, &[], binding(), 1.0, 8).is_err());
    let mut observer = |p: FitProgress| {
        if p.phase == FitPhase::Preprocessing {
            FitDirective::Cancel
        } else {
            FitDirective::Continue
        }
    };
    let failure = PreparedFit::fit_controlled(
        &data,
        &labels,
        &manifest,
        &[],
        binding(),
        1.0,
        8,
        &mut FitControl::with_observer(&mut observer),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::Cancelled);
    assert_eq!(failure.progress.phase, FitPhase::Preprocessing);
}

#[test]
fn g08_06_prepared_moments_products_legacy_separation() {
    let manifest = vec![
        PrimaryBase {
            base_instance: "synthetic|a".into(),
            instance: "synthetic|a".into(),
            vertices: 3,
        },
        PrimaryBase {
            base_instance: "synthetic|b".into(),
            instance: "synthetic|b".into(),
            vertices: 4,
        },
    ];
    let features = vec![
        FeatureColumn {
            name: "x".into(),
            group: "X".into(),
            kind: FeatureKind::Optional,
        },
        FeatureColumn {
            name: "X_missing".into(),
            group: "X".into(),
            kind: FeatureKind::MissingIndicator,
        },
        FeatureColumn {
            name: "y".into(),
            group: "Y".into(),
            kind: FeatureKind::Optional,
        },
        FeatureColumn {
            name: "Y_missing".into(),
            group: "Y".into(),
            kind: FeatureKind::MissingIndicator,
        },
    ];
    let mut values = Vec::new();
    for i in 0..9 {
        let x = [0, 1, 3, 4, 5].contains(&i).then_some((i + 1) as f64);
        let y = [0, 1, 2, 3, 6].contains(&i).then_some((2 * i + 3) as f64);
        values.extend([
            x,
            Some(if x.is_none() { 1.0 } else { 0.0 }),
            y,
            Some(if y.is_none() { 1.0 } else { 0.0 }),
        ]);
    }
    let d = MaskedDataset::new(features, rows(&manifest), values).unwrap();
    let product = Interaction {
        name: "x_y".into(),
        left: "x".into(),
        right: "y".into(),
    };
    let p = FrozenPreprocessor::fit(&d, &manifest, &[product], binding(), 8).unwrap();
    let snapshot = p.snapshot();
    let t = &snapshot.terms[4];
    assert_eq!((t.observed_bases, t.observed_rows), (2, 3));
    let z = |i: usize, j: usize| {
        (d.row_values(i).unwrap()[j].unwrap() - snapshot.terms[j].mean.unwrap())
            / snapshot.terms[j].scale.unwrap()
    };
    let expected = 0.25 * z(0, 0) * z(0, 2) + 0.25 * z(1, 0) * z(1, 2) + 0.5 * z(3, 0) * z(3, 2);
    near(t.mean.unwrap(), expected);
    let imputed = p
        .transform_row(d.features(), d.row_values(2).unwrap())
        .unwrap();
    near(imputed.values[4], 0.0);
    // SOURCE: Raw-product average is a different convention, never substituted.
    let raw_average = 0.25 * 1.0 * 3.0 + 0.25 * 2.0 * 5.0 + 0.5 * 4.0 * 9.0;
    assert!((expected - raw_average).abs() > 1.0);
}

#[test]
fn g08_06_objective_gradient_reference_and_zero_init() {
    let x = [-2.0, -1.0, 1.0, 2.0];
    let y = [0.0, 0.0, 1.0, 1.0];
    let w = [0.25; 4];
    let zero = objective_gradient_fixture(&x, &y, &w, &[0.0, 0.0], 0.1).unwrap();
    near(zero.objective, 2.0_f64.ln());
    near(zero.gradient[0], 0.0);
    near(zero.gradient[1], -0.75);
    assert_eq!(
        iteration_fixture(&x, &y, &w, &[0.0, 0.0], 0.1, 0.5).unwrap(),
        vec![0.0, 0.375]
    );
    let beta = [0.2, -0.3];
    let l2 = 0.1;
    let evaluated = objective_gradient_fixture(&x, &y, &w, &beta, l2).unwrap();
    let loss = |b: &[f64; 2]| {
        x.iter()
            .zip(&y)
            .map(|(x, y)| {
                let z = b[0] + b[1] * x;
                0.25 * ((1.0 + z.exp()).ln() - y * z)
            })
            .sum::<f64>()
            + 0.5 * l2 * b[1] * b[1]
    };
    near(evaluated.objective, loss(&beta));
    for j in 0..2 {
        let mut plus = beta;
        let mut minus = beta;
        plus[j] += 1e-6;
        minus[j] -= 1e-6;
        assert!(((loss(&plus) - loss(&minus)) / 2e-6 - evaluated.gradient[j]).abs() < 1e-8);
    }
    let no_ridge = objective_gradient_fixture(&x, &y, &w, &beta, 0.0).unwrap();
    near(evaluated.gradient[0], no_ridge.gradient[0]);
    near(evaluated.gradient[1] - no_ridge.gradient[1], l2 * beta[1]);

    // SOURCE: Exact helper admission boundaries; no study data are used.
    let boundary = objective_gradient_fixture(
        &vec![0.0; 64 * 16],
        &(0..64).map(|i| (i % 2) as f64).collect::<Vec<_>>(),
        &vec![1.0 / 64.0; 64],
        &vec![0.0; 17],
        0.0,
    )
    .unwrap();
    near(boundary.objective, 2.0_f64.ln());
    assert_eq!(boundary.gradient, vec![0.0; 17]);
    let minimum = objective_gradient_fixture(&[0.0], &[0.0], &[1.0], &[0.0, 0.0], 0.0).unwrap();
    near(minimum.objective, 2.0_f64.ln());
    assert_eq!(minimum.gradient, vec![0.5, 0.0]);
    let mut cases = vec![
        ("empty beta", vec![0.0], vec![0.0], vec![1.0], vec![], 0.0),
        ("zero slopes", vec![], vec![0.0], vec![1.0], vec![0.0], 0.0),
        (
            "seventeen slopes",
            vec![0.0; 17],
            vec![0.0],
            vec![1.0],
            vec![0.0; 18],
            0.0,
        ),
        ("zero rows", vec![], vec![], vec![], vec![0.0, 0.0], 0.0),
        (
            "sixty-five rows",
            vec![0.0; 65],
            vec![0.0; 65],
            vec![1.0 / 65.0; 65],
            vec![0.0, 0.0],
            0.0,
        ),
        (
            "short matrix",
            vec![],
            vec![0.0],
            vec![1.0],
            vec![0.0, 0.0],
            0.0,
        ),
        (
            "long matrix",
            vec![0.0; 2],
            vec![0.0],
            vec![1.0],
            vec![0.0, 0.0],
            0.0,
        ),
        (
            "short weights",
            vec![0.0],
            vec![0.0],
            vec![],
            vec![0.0, 0.0],
            0.0,
        ),
        (
            "long weights",
            vec![0.0],
            vec![0.0],
            vec![0.5, 0.5],
            vec![0.0, 0.0],
            0.0,
        ),
    ];
    for y in [-1.0, 0.5, 2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        cases.push((
            "invalid response",
            vec![0.0],
            vec![y],
            vec![1.0],
            vec![0.0, 0.0],
            0.0,
        ));
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        cases.push((
            "nonfinite matrix",
            vec![v],
            vec![0.0],
            vec![1.0],
            vec![0.0, 0.0],
            0.0,
        ));
        cases.push((
            "nonfinite intercept",
            vec![0.0],
            vec![0.0],
            vec![1.0],
            vec![v, 0.0],
            0.0,
        ));
        cases.push((
            "nonfinite slope",
            vec![0.0],
            vec![0.0],
            vec![1.0],
            vec![0.0, v],
            0.0,
        ));
    }
    for w in [
        0.0,
        -1.0,
        0.5,
        2.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        cases.push((
            "invalid weight",
            vec![0.0],
            vec![0.0],
            vec![w],
            vec![0.0, 0.0],
            0.0,
        ));
    }
    for l2 in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        cases.push((
            "invalid ridge",
            vec![0.0],
            vec![0.0],
            vec![1.0],
            vec![0.0, 0.0],
            l2,
        ));
    }
    assert_eq!(cases.len(), 35);
    for (name, matrix, responses, weights, beta, l2) in cases {
        let expected = if name == "empty beta" {
            "fixture coefficients"
        } else {
            "bounded objective fixture"
        };
        assert_eq!(
            objective_gradient_fixture(&matrix, &responses, &weights, &beta, l2),
            Err(ModelError::InvalidData(expected.into())),
            "C412-F02: {name}"
        );
    }
    for step in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            iteration_fixture(&[0.0], &[0.0], &[1.0], &[0.0, 0.0], 0.0, step),
            Err(ModelError::InvalidConfiguration("fixture step".into()))
        );
    }
    // SOURCE: Finite objective and gradient; overflow happens in actual update.
    let before = objective_gradient_fixture(&[4.0], &[0.0], &[1.0], &[0.0, 0.0], 0.0).unwrap();
    near(before.objective, 2.0_f64.ln());
    assert_eq!(before.gradient, vec![0.5, 2.0]);
    assert_eq!(
        iteration_fixture(&[4.0], &[0.0], &[1.0], &[0.0, 0.0], 0.0, f64::MAX),
        Err(ModelError::NumericOverflow)
    );
}

#[test]
fn g08_06_convergence_iteration_and_injected_deadline() {
    let (d, split) = dense(vec![-1.0, 1.0]);
    let legacy = fit(&d, &split, "train", &[], &config()).unwrap();
    let mut control = FitControl::registered();
    let bounded = fit_controlled(&d, &split, "train", &[], &config(), &mut control).unwrap();
    assert!(bounded.report.converged);
    assert_eq!(bounded, legacy);
    assert_eq!(control.progress().phase, FitPhase::Converged);
    assert_eq!(control.version(), FIT_CONTROL_VERSION);
    assert!(fit_controlled(&d, &split, "train", &[], &config(), &mut control).is_err());
    let mut excessive = config();
    excessive.max_iterations = 10_001;
    let failure = fit_controlled(
        &d,
        &split,
        "train",
        &[],
        &excessive,
        &mut FitControl::registered(),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::InputIntegrity);
    let mut cfg = config();
    cfg.max_iterations = 1;
    let mut c = FitControl::registered();
    let limited = fit_controlled(&d, &split, "train", &[], &cfg, &mut c).unwrap();
    assert!(!limited.report.converged);
    assert_eq!(limited.report.iterations, 1);
    assert_eq!(c.progress().phase, FitPhase::IterationLimit);
    let mut c = FitControl::with_elapsed_source(|| Duration::from_secs(300));
    let failure = fit_controlled(&d, &split, "train", &[], &config(), &mut c).unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::Deadline);
    assert_eq!(failure.progress.phase, FitPhase::Admission);
    assert_eq!(
        c.checkpoint(FitPhase::Step, 0, 0),
        Err(ModelError::FitDeadline)
    );
    let mut c = FitControl::with_elapsed_source(|| Duration::from_millis(299_999));
    assert!(
        fit_controlled(&d, &split, "train", &[], &config(), &mut c)
            .unwrap()
            .report
            .converged
    );
    // SOURCE: A callback can consume time; the after-callback poll must refuse
    // its late step, with deadline taking precedence over simultaneous cancel.
    let elapsed = std::cell::Cell::new(Duration::ZERO);
    let mut late = |p: FitProgress| {
        if p.phase == FitPhase::Step {
            elapsed.set(Duration::from_secs(300));
            FitDirective::Cancel
        } else {
            FitDirective::Continue
        }
    };
    let mut c = FitControl::with_test_sources(|| elapsed.get(), &mut late);
    let failure = fit_controlled(&d, &split, "train", &[], &config(), &mut c).unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::Deadline);
    assert_eq!(failure.progress.phase, FitPhase::Step);
    assert_eq!(failure.progress.iterations, 0);
    // SOURCE: Reject cancellation even at the final convergence checkpoint.
    let mut callback = |p: FitProgress| {
        if p.phase == FitPhase::Converged {
            FitDirective::Cancel
        } else {
            FitDirective::Continue
        }
    };
    let failure = fit_controlled(
        &d,
        &split,
        "train",
        &[],
        &config(),
        &mut FitControl::with_observer(&mut callback),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::Cancelled);
    assert_eq!(failure.progress.phase, FitPhase::Converged);
}

#[test]
fn g08_06_nonfinite_input_vs_optimizer_phase() {
    // SOURCE: C412-F01 R0 witness is first, so R0 fails for admission ordering.
    let (admission_data, admission_labels, _) = small();
    let mut bad_registry = binding();
    bad_registry.registry_sha256 = "invalid".into();
    let mut admissions = vec![(bad_registry, 8, vec![], "transform binding")];
    for field in 0..4 {
        let mut b = binding();
        match field {
            0 => b.protocol_sha256 = "invalid".into(),
            1 => b.manifest_sha256 = "invalid".into(),
            2 => b.source_sha256 = "invalid".into(),
            _ => b.fold = "fold|0".into(),
        }
        admissions.push((b, 8, vec![], "transform binding"));
    }
    admissions.push((binding(), 0, vec![], "preprocessing term limit"));
    admissions.push((
        binding(),
        8,
        vec![Interaction {
            name: "bad".into(),
            left: "absent".into(),
            right: "x".into(),
        }],
        "interaction needs original columns",
    ));
    for (b, max_terms, interactions, expected) in admissions {
        let calls = std::cell::Cell::new(0);
        let clocks = std::cell::Cell::new(0);
        let mut observer = |_: FitProgress| {
            calls.set(calls.get() + 1);
            FitDirective::Cancel
        };
        let mut control = FitControl::with_test_sources(
            || {
                clocks.set(clocks.get() + 1);
                Duration::from_secs(300)
            },
            &mut observer,
        );
        let failure = PreparedFit::fit_controlled(
            &admission_data,
            &admission_labels,
            &[],
            &interactions,
            b,
            1.0,
            max_terms,
            &mut control,
        )
        .unwrap_err();
        assert_eq!(
            failure.kind,
            FitFailureKind::InputIntegrity,
            "C412-F01: empty manifest must not hide independent integrity failure"
        );
        assert_eq!(failure.progress.phase, FitPhase::Admission);
        assert_eq!(
            failure.error,
            ModelError::InvalidConfiguration(expected.into())
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(clocks.get(), 0);
    }
    let calls = std::cell::Cell::new(0);
    let mut observer = |_: FitProgress| {
        calls.set(calls.get() + 1);
        FitDirective::Cancel
    };
    let failure = PreparedFit::fit_controlled(
        &admission_data,
        &admission_labels,
        &[],
        &[],
        binding(),
        1.0,
        8,
        &mut FitControl::with_observer(&mut observer),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::TrainingUnavailable);
    assert_eq!(failure.error, ModelError::NoTrainingRows);
    assert_eq!(failure.progress.phase, FitPhase::Admission);
    assert_eq!(calls.get(), 0);
    // SOURCE: Generic controlled selection can have no known row or one class;
    // registered prepared UNKNOWN input below remains an integrity error.
    let (valid, _) = dense(vec![-1.0, 1.0]);
    for (labels, error) in [
        (
            vec![EdgeLabel::Unknown, EdgeLabel::Unknown],
            ModelError::NoTrainingRows,
        ),
        (
            vec![EdgeLabel::All, EdgeLabel::All],
            ModelError::MissingClass,
        ),
        (vec![EdgeLabel::No, EdgeLabel::No], ModelError::MissingClass),
        (
            vec![EdgeLabel::Unknown, EdgeLabel::All],
            ModelError::MissingClass,
        ),
    ] {
        let d = Dataset::new(
            valid.columns().to_vec(),
            valid.rows().to_vec(),
            vec![-1.0, 1.0],
            labels,
        )
        .unwrap();
        let split = SplitPlan::new(
            &d,
            vec![
                ("fixture|a".into(), "train".into()),
                ("fixture|b".into(), "train".into()),
            ],
        )
        .unwrap();
        let failure = fit_controlled(
            &d,
            &split,
            "train",
            &[],
            &config(),
            &mut FitControl::registered(),
        )
        .unwrap_err();
        assert_eq!(failure.kind, FitFailureKind::TrainingUnavailable);
        assert_eq!(failure.error, error);
        assert_eq!(failure.progress.phase, FitPhase::Admission);
    }

    let (d, split) = dense(vec![1e200, -1e200]);
    let failure = fit_controlled(
        &d,
        &split,
        "train",
        &[],
        &config(),
        &mut FitControl::registered(),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::OptimizerNumeric);
    assert_eq!(failure.progress.phase, FitPhase::OptimizerSetup);
    let mut cfg = config();
    cfg.gradient_tolerance = 1e-6;
    let failure = fit_controlled(
        &d,
        &split,
        "train",
        &[],
        &cfg,
        &mut FitControl::registered(),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::InputIntegrity);
    assert!(
        Dataset::new(
            vec!["x".into()],
            d.rows().to_vec(),
            vec![f64::NAN, 0.0],
            d.labels().to_vec()
        )
        .is_err()
    );
    let (data, labels, manifest) = small();
    let huge = MaskedDataset::new(
        data.features().to_vec(),
        data.rows().to_vec(),
        vec![
            Some(1e200),
            Some(-1e200),
            Some(0.0),
            Some(1e200),
            Some(-1e200),
            Some(0.0),
        ],
    )
    .unwrap();
    let failure = PreparedFit::fit_controlled(
        &huge,
        &labels,
        &manifest,
        &[],
        binding(),
        1.0,
        8,
        &mut FitControl::registered(),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::PreprocessingNumeric);
    // SOURCE: A local cancellation does not hide an observable integrity error.
    let mut cancel = |_: FitProgress| FitDirective::Cancel;
    let mut invalid_binding = binding();
    invalid_binding.registry_sha256 = "invalid".into();
    let failure = PreparedFit::fit_controlled(
        &data,
        &labels,
        &manifest,
        &[],
        invalid_binding,
        1.0,
        8,
        &mut FitControl::with_observer(&mut cancel),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::InputIntegrity);
    assert_eq!(failure.progress.phase, FitPhase::Admission);
    let mut bad_labels = labels.clone();
    bad_labels[0] = EdgeLabel::Unknown;
    let failure = PreparedFit::fit_controlled(
        &data,
        &bad_labels,
        &manifest,
        &[],
        binding(),
        1.0,
        8,
        &mut FitControl::with_observer(&mut cancel),
    )
    .unwrap_err();
    assert_eq!(failure.kind, FitFailureKind::InputIntegrity);
    let model = PreparedFit::fit(&data, &labels, &manifest, &[], binding(), 1.0, 8)
        .unwrap()
        .into_model()
        .unwrap();
    assert!(
        model
            .raw_logit_row(data.features(), &[Some(f64::NAN)])
            .is_err()
    );
}

#[test]
fn g08_06_durable_artifact_and_binding_negatives() {
    let (data, labels, manifest) = small();
    let model = PreparedFit::fit(&data, &labels, &manifest, &[], binding(), 1.0, 8)
        .unwrap()
        .into_model()
        .unwrap();
    let artifact = model.artifact();
    let limits = ImportLimits {
        max_bytes: 100_000,
        max_terms: 8,
    };
    let durable = model.to_text();
    let decoded = PreparedModel::from_text(&durable, &binding(), limits).unwrap();
    assert_eq!(decoded, model);
    assert_eq!(decoded.to_text(), durable);
    assert!(
        PreparedModel::from_text(
            &durable,
            &binding(),
            ImportLimits {
                max_bytes: durable.len() - 1,
                max_terms: 8
            }
        )
        .is_err()
    );
    assert!(
        PreparedModel::from_text(&(durable.clone() + "trailing\n"), &binding(), limits).is_err()
    );

    let restored = PreparedModel::from_artifact(artifact.clone(), &binding(), limits).unwrap();
    assert_eq!(model, restored);
    for i in 0..data.rows().len() {
        assert_eq!(
            model
                .raw_logit_row(data.features(), data.row_values(i).unwrap())
                .unwrap(),
            restored
                .raw_logit_row(data.features(), data.row_values(i).unwrap())
                .unwrap()
        );
    }
    let mut wrong = binding();
    wrong.source_sha256 = "e".repeat(64);
    assert!(PreparedModel::from_artifact(artifact.clone(), &wrong, limits).is_err());
    let mut unconverged = artifact.clone();
    unconverged.report.converged = false;
    assert!(PreparedModel::from_artifact(unconverged, &binding(), limits).is_err());
    let mut nonfinite = artifact.clone();
    nonfinite.report.final_objective = f64::NAN;
    assert!(PreparedModel::from_artifact(nonfinite, &binding(), limits).is_err());
    let mut corrupt = artifact;
    let prefix = "intercept\t";
    let pos = corrupt.model_text.find(prefix).unwrap() + prefix.len();
    corrupt
        .model_text
        .replace_range(pos..pos + 16, "7ff8000000000000");
    assert!(PreparedModel::from_artifact(corrupt, &binding(), limits).is_err());
}
