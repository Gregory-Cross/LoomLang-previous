use super::preprocess::*;
use super::{EdgeLabel, EdgeRow, ImportLimits, Interaction};

fn binding() -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: "c".repeat(64),
        registry_sha256: "a".repeat(64),
        manifest_sha256: "d".repeat(64),
        source_sha256: "b".repeat(64),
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
fn optional(name: &str, group: &str) -> FeatureColumn {
    FeatureColumn {
        name: name.into(),
        group: group.into(),
        kind: FeatureKind::Optional,
    }
}
fn indicator(group: &str) -> FeatureColumn {
    FeatureColumn {
        name: format!("{group}_missing"),
        group: group.into(),
        kind: FeatureKind::MissingIndicator,
    }
}
fn manifest() -> Vec<PrimaryBase> {
    vec![
        PrimaryBase {
            base_instance: "a".into(),
            instance: "a0".into(),
            vertices: 3,
        },
        PrimaryBase {
            base_instance: "b".into(),
            instance: "b0".into(),
            vertices: 4,
        },
    ]
}
fn rows(bases: &[PrimaryBase]) -> Vec<EdgeRow> {
    bases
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
fn data(features: Vec<FeatureColumn>, values: Vec<Vec<Option<f64>>>) -> MaskedDataset {
    MaskedDataset::new(
        features,
        rows(&manifest()),
        values.into_iter().flatten().collect(),
    )
    .unwrap()
}
fn product(left: &str, right: &str) -> Interaction {
    Interaction {
        name: format!("{left}_X_{right}"),
        left: left.into(),
        right: right.into(),
    }
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-11, "{a} != {b}");
}

#[test]
fn q0005_equal_base_moments_refute_row_weighting() {
    let d = data(
        vec![required("x")],
        (0..9)
            .map(|i| vec![Some(if i < 3 { 0.0 } else { 2.0 })])
            .collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[], binding(), 10).unwrap();
    let t = &p.snapshot().terms[0];
    near(t.mean.unwrap(), 1.0);
    near(t.scale.unwrap(), 1.0);
    assert_eq!((t.observed_bases, t.observed_rows), (2, 9));
    near(
        p.transform_row(d.features(), d.row_values(0).unwrap())
            .unwrap()
            .values[0],
        -1.0,
    );
    near(
        p.transform_row(d.features(), d.row_values(8).unwrap())
            .unwrap()
            .values[0],
        1.0,
    );
}

#[test]
fn q0005_column_specific_masks_reweight_observed_bases() {
    let mut values = vec![vec![None, Some(1.0)]; 9];
    values[0] = vec![Some(0.0), Some(0.0)];
    for r in &mut values[3..] {
        *r = vec![Some(2.0), Some(0.0)];
    }
    let d = data(vec![optional("x", "P"), indicator("P")], values);
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[], binding(), 10).unwrap();
    let t = &p.snapshot().terms[0];
    near(t.mean.unwrap(), 1.0);
    near(t.scale.unwrap(), 1.0);
    assert_eq!((t.observed_bases, t.observed_rows), (2, 7));
    assert_eq!(
        p.transform_row(d.features(), d.row_values(1).unwrap())
            .unwrap()
            .values[0],
        0.0
    );
}

#[test]
fn q0005_products_use_standardized_parents_before_own_moments() {
    let bases = vec![PrimaryBase {
        base_instance: "a".into(),
        instance: "a0".into(),
        vertices: 3,
    }];
    let d = MaskedDataset::new(
        vec![required("x"), required("y")],
        rows(&bases),
        vec![
            Some(10.0),
            Some(2.0),
            Some(12.0),
            Some(4.0),
            Some(14.0),
            Some(8.0),
        ],
    )
    .unwrap();
    let p = FrozenPreprocessor::fit(&d, &bases, &[product("x", "y")], binding(), 10).unwrap();
    let s = p.snapshot();
    let a = &s.terms[0];
    let b = &s.terms[1];
    let t = &s.terms[2];
    let parent_products = (0..3)
        .map(|i| {
            let r = d.row_values(i).unwrap();
            (r[0].unwrap() - a.mean.unwrap()) / a.scale.unwrap() * (r[1].unwrap() - b.mean.unwrap())
                / b.scale.unwrap()
        })
        .collect::<Vec<_>>();
    let mean = parent_products.iter().sum::<f64>() / 3.0;
    near(t.mean.unwrap(), mean);
    let sd = (parent_products
        .iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f64>()
        / 3.0)
        .sqrt();
    near(t.scale.unwrap(), sd);
    for (i, x) in parent_products.iter().enumerate() {
        near(
            p.transform_row(d.features(), d.row_values(i).unwrap())
                .unwrap()
                .values[2],
            (x - mean) / sd,
        );
    }
    assert!((mean - (20.0 + 48.0 + 112.0) / 3.0).abs() > 10.0);
}

#[test]
fn q0005_product_original_mask_and_product_mean_imputation() {
    // Only rows0,1,3 jointly observe x/y: their base masses are1/2 each,
    // rather than three row masses or imputed-parent pseudo-observations.
    let mut v = Vec::new();
    for i in 0..9 {
        let x = if [0, 1, 3, 4, 5].contains(&i) {
            Some((i + 1) as f64)
        } else {
            None
        };
        let y = if [0, 1, 2, 3, 6].contains(&i) {
            Some((2 * i + 3) as f64)
        } else {
            None
        };
        v.push(vec![
            x,
            Some(if x.is_some() { 0.0 } else { 1.0 }),
            y,
            Some(if y.is_some() { 0.0 } else { 1.0 }),
        ]);
    }
    let d = data(
        vec![
            optional("x", "X"),
            indicator("X"),
            optional("y", "Y"),
            indicator("Y"),
        ],
        v,
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[product("x", "y")], binding(), 20).unwrap();
    let s = p.snapshot();
    let t = &s.terms[4];
    assert_eq!((t.observed_bases, t.observed_rows), (2, 3));
    let z = |i: usize, j: usize| {
        (d.row_values(i).unwrap()[j].unwrap() - s.terms[j].mean.unwrap())
            / s.terms[j].scale.unwrap()
    };
    let expected = 0.25 * z(0, 0) * z(0, 2) + 0.25 * z(1, 0) * z(1, 2) + 0.5 * z(3, 0) * z(3, 2);
    near(t.mean.unwrap(), expected);
    assert!(expected.abs() > 1e-3);
    let r = p
        .transform_row(d.features(), d.row_values(2).unwrap())
        .unwrap();
    assert_eq!(*r.values.last().unwrap(), 0.0);
    assert!((-expected / t.scale.unwrap()).abs() > 1e-3);
}

#[test]
fn q0005_drop_absent_constant_and_dependent_terms() {
    let d = data(
        vec![required("x"), optional("absent", "P"), indicator("P")],
        (0..9)
            .map(|i| vec![Some(i as f64), None, Some(1.0)])
            .collect(),
    );
    let p = FrozenPreprocessor::fit(
        &d,
        &manifest(),
        &[product("x", "absent"), product("x", "P_missing")],
        binding(),
        20,
    )
    .unwrap();
    let s = p.snapshot();
    assert_eq!(s.terms[1].disposition, DropReason::AllMissing);
    assert_eq!(s.terms[1].mean, None);
    assert_eq!(s.terms[1].imputation_value(), 0.0);
    assert_eq!(s.terms[2].disposition, DropReason::Constant);
    assert_eq!(s.terms[3].disposition, DropReason::ParentDropped);
    assert_eq!(s.terms[4].disposition, DropReason::ParentDropped);
    assert_eq!(p.columns(), vec!["x"]);
    let r = p
        .transform_row(d.features(), &[Some(2.0), Some(7.0), Some(0.0)])
        .unwrap();
    assert_eq!(r.values.len(), 1);
    assert_eq!(r.changed_dropped_columns, vec!["absent", "P_missing"]);
}

#[test]
fn q0005_all_missing_joint_product_and_square_rules() {
    let d = data(
        vec![
            optional("x", "X"),
            indicator("X"),
            optional("y", "Y"),
            indicator("Y"),
        ],
        (0..9)
            .map(|i| {
                if i % 2 == 0 {
                    vec![Some(i as f64), Some(0.0), None, Some(1.0)]
                } else {
                    vec![None, Some(1.0), Some(i as f64), Some(0.0)]
                }
            })
            .collect(),
    );
    let p = FrozenPreprocessor::fit(
        &d,
        &manifest(),
        &[product("x", "y"), product("x", "x")],
        binding(),
        20,
    )
    .unwrap();
    let s = p.snapshot();
    assert_eq!(s.terms[4].disposition, DropReason::AllMissing);
    assert_eq!(s.terms[5].observed_rows, s.terms[0].observed_rows);
    assert_eq!(s.terms[5].observed_bases, s.terms[0].observed_bases);
}

#[test]
fn q0005_indicator_products_are_observed_when_group_missing() {
    let d = data(
        vec![required("x"), optional("p", "P"), indicator("P")],
        (0..9)
            .map(|i| {
                vec![
                    Some(i as f64),
                    if i % 2 == 0 { Some(i as f64) } else { None },
                    Some((i % 2) as f64),
                ]
            })
            .collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[product("x", "P_missing")], binding(), 20)
        .unwrap();
    assert_eq!(p.snapshot().terms[3].observed_rows, 9);
    assert!(
        p.transform_row(d.features(), d.row_values(1).unwrap())
            .unwrap()
            .values
            .last()
            .unwrap()
            .is_finite()
    );
    // SOURCE: M STATUS_ONLY includes indicators without their numeric groups.
    let status = data(
        vec![required("x"), indicator("P")],
        (0..9)
            .map(|i| vec![Some(i as f64), Some((i % 2) as f64)])
            .collect(),
    );
    let p = FrozenPreprocessor::fit(
        &status,
        &manifest(),
        &[product("x", "P_missing")],
        binding(),
        10,
    )
    .unwrap();
    assert_eq!(p.snapshot().terms[2].observed_rows, 9);
    let mut malformed = status.row_values(0).unwrap().to_vec();
    malformed[1] = Some(2.0);
    assert!(p.transform_row(status.features(), &malformed).is_err());
    malformed[1] = None;
    assert!(p.transform_row(status.features(), &malformed).is_err());
}

#[test]
fn q0005_unseen_missing_state_is_reported_without_schema_growth() {
    let d = data(
        vec![optional("x", "P"), indicator("P")],
        (0..9).map(|i| vec![Some(i as f64), Some(0.0)]).collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[], binding(), 10).unwrap();
    let before = p.snapshot();
    let r = p.transform_row(d.features(), &[None, Some(1.0)]).unwrap();
    assert_eq!(r.values, vec![0.0]);
    assert_eq!(r.new_missing_columns, vec!["x"]);
    assert_eq!(r.changed_dropped_columns, vec!["P_missing"]);
    assert_eq!(before, p.snapshot());
}

#[test]
fn q0005_fold_exclusion_and_canonical_reduction() {
    let features = vec![required("x")];
    let m = manifest();
    let mut r = rows(&m);
    let mut values = (0..9).map(|i| Some(i as f64)).collect::<Vec<_>>();
    r.push(EdgeRow {
        base_instance: "holdout".into(),
        instance: "h0".into(),
        from: 0,
        to: 1,
    });
    values.push(Some(1e100));
    let d = MaskedDataset::new(features.clone(), r.clone(), values.clone()).unwrap();
    let p = FrozenPreprocessor::fit(&d, &m, &[], binding(), 10).unwrap();
    values[9] = Some(-1e100);
    r.reverse();
    values.reverse();
    let other = MaskedDataset::new(features, r, values).unwrap();
    assert_eq!(
        p.snapshot(),
        FrozenPreprocessor::fit(&other, &m, &[], binding(), 10)
            .unwrap()
            .snapshot()
    );
}

#[test]
fn q0005_reject_incomplete_unknown_sibling_and_malformed_features() {
    let f = vec![required("x")];
    let m = manifest();
    let r = rows(&m);
    let d = MaskedDataset::new(
        f.clone(),
        r.clone(),
        (0..9).map(|i| Some(i as f64)).collect(),
    )
    .unwrap();
    let mut labels = vec![EdgeLabel::No; 9];
    labels[0] = EdgeLabel::All;
    labels[8] = EdgeLabel::Unknown;
    assert!(PreparedFit::fit(&d, &labels, &m, &[], binding(), 0.1, 10).is_err());
    let missing = MaskedDataset::new(f.clone(), r[..8].to_vec(), vec![Some(1.0); 8]).unwrap();
    assert!(FrozenPreprocessor::fit(&missing, &m, &[], binding(), 10).is_err());
    let mut sibling = r.clone();
    sibling[0].instance = "sibling".into();
    let d2 = MaskedDataset::new(f.clone(), sibling, vec![Some(1.0); 9]).unwrap();
    assert!(FrozenPreprocessor::fit(&d2, &m, &[], binding(), 10).is_err());
    assert!(MaskedDataset::new(f.clone(), r.clone(), vec![None; 9]).is_err());
    assert!(MaskedDataset::new(f, r.clone(), vec![Some(f64::NAN); 9]).is_err());
    let group = vec![optional("x", "P"), optional("y", "P"), indicator("P")];
    assert!(MaskedDataset::new(group, r, vec![Some(1.0), None, Some(0.0)].repeat(9)).is_err());
}

#[test]
fn q0005_snapshot_import_rejects_corruption_and_term_limits() {
    let d = data(
        vec![required("x")],
        (0..9).map(|i| vec![Some(i as f64)]).collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[product("x", "x")], binding(), 10).unwrap();
    assert_eq!(
        p,
        FrozenPreprocessor::from_snapshot(p.snapshot(), 10).unwrap()
    );
    assert!(FrozenPreprocessor::from_snapshot(p.snapshot(), 1).is_err());
    let mut s = p.snapshot();
    s.terms[0].scale = Some(f64::NAN);
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    let mut s = p.snapshot();
    s.terms[1].expression = TermExpression::Product(999, 0);
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    assert!(
        FrozenPreprocessor::fit(
            &d,
            &manifest(),
            &[product("x", "x"), product("x", "x")],
            binding(),
            10
        )
        .is_err()
    );
}

#[test]
fn q0005_prepared_fit_score_import_and_eligibility_gate() {
    let d = data(
        vec![required("x"), optional("p", "P"), indicator("P")],
        (0..9)
            .map(|i| {
                vec![
                    Some(i as f64),
                    if i % 2 == 0 {
                        Some((i * i) as f64)
                    } else {
                        None
                    },
                    Some((i % 2) as f64),
                ]
            })
            .collect(),
    );
    let labels = (0..9)
        .map(|i| {
            if i % 3 == 0 {
                EdgeLabel::All
            } else {
                EdgeLabel::No
            }
        })
        .collect::<Vec<_>>();
    let f = PreparedFit::fit(
        &d,
        &labels,
        &manifest(),
        &[product("x", "p")],
        binding(),
        0.1,
        20,
    )
    .unwrap();
    assert!(f.report().converged);
    let model = f.into_model().unwrap();
    let artifact = model.artifact();
    let copy = PreparedModel::from_artifact(
        artifact.clone(),
        &binding(),
        ImportLimits {
            max_bytes: 100000,
            max_terms: 20,
        },
    )
    .unwrap();
    for i in 0..9 {
        assert_eq!(
            model
                .score_row(d.features(), d.row_values(i).unwrap())
                .unwrap(),
            copy.score_row(d.features(), d.row_values(i).unwrap())
                .unwrap()
        );
    }
    let report = model.coefficient_report().unwrap();
    assert!(report.contains("z(x)*z(p)") && report.contains("[RAW]") && report.contains("[P]"));
    let mut bad = artifact.clone();
    bad.report.converged = false;
    assert!(
        PreparedModel::from_artifact(
            bad,
            &binding(),
            ImportLimits {
                max_bytes: 100000,
                max_terms: 20
            }
        )
        .is_err()
    );
    let mut expected = binding();
    expected.fold = "other".into();
    assert!(
        PreparedModel::from_artifact(
            artifact,
            &expected,
            ImportLimits {
                max_bytes: 100000,
                max_terms: 20
            }
        )
        .is_err()
    );
    assert!(PreparedFit::fit(&d, &labels, &manifest(), &[], binding(), 0.2, 20).is_err());
}

#[test]
fn q0005_registered_ridge_reference_after_parent_standardization() {
    // SOURCE: By symmetry only the product slope is nonzero. Its optimum t
    // solves0.1*t=1/(1+exp(t)); independent scalar bisection gives p=.836649...
    let m = (0..4)
        .map(|i| PrimaryBase {
            base_instance: format!("b{i}"),
            instance: format!("i{i}"),
            vertices: 2,
        })
        .collect::<Vec<_>>();
    let d = MaskedDataset::new(
        vec![required("x"), required("y")],
        rows(&m),
        vec![1.0, 1.0, 1.0, 3.0, 3.0, 1.0, 3.0, 3.0]
            .into_iter()
            .map(Some)
            .collect(),
    )
    .unwrap();
    let labels = vec![EdgeLabel::All, EdgeLabel::No, EdgeLabel::No, EdgeLabel::All];
    let model = PreparedFit::fit(&d, &labels, &m, &[product("x", "y")], binding(), 0.1, 10)
        .unwrap()
        .into_model()
        .unwrap();
    let snapshot = model.preprocessing().snapshot();
    assert_eq!(snapshot.terms[2].mean, Some(0.0));
    assert_eq!(snapshot.terms[2].scale, Some(1.0));
    let core = super::Model::from_text(
        &model.artifact().model_text,
        ImportLimits {
            max_bytes: 100000,
            max_terms: 10,
        },
    )
    .unwrap();
    near(core.standardized_intercept(), 0.0);
    near(core.standardized_coefficients()[0], 0.0);
    near(core.standardized_coefficients()[1], 0.0);
    assert!((core.standardized_coefficients()[2] - 1.6335061701558464).abs() < 1e-6);
    for i in 0..4 {
        let p = model
            .score_row(d.features(), d.row_values(i).unwrap())
            .unwrap()
            .0;
        let expected = if i == 0 || i == 3 {
            0.8366493829844153
        } else {
            0.1633506170155847
        };
        assert!((p - expected).abs() < 1e-6);
    }
}

#[test]
fn q0005_durable_prepared_artifact_roundtrip_and_boundaries() {
    let d = data(
        vec![required("x")],
        (0..9).map(|i| vec![Some(i as f64)]).collect(),
    );
    let labels = (0..9)
        .map(|i| {
            if i % 3 == 0 {
                EdgeLabel::All
            } else {
                EdgeLabel::No
            }
        })
        .collect::<Vec<_>>();
    let model = PreparedFit::fit(&d, &labels, &manifest(), &[], binding(), 0.1, 10)
        .unwrap()
        .into_model()
        .unwrap();
    let text = model.to_text();
    let limits = || ImportLimits {
        max_bytes: text.len(),
        max_terms: 10,
    };
    let copy = PreparedModel::from_text(&text, &binding(), limits()).unwrap();
    assert_eq!(copy.to_text(), text);
    assert_eq!(copy.artifact(), model.artifact());
    assert!(
        PreparedModel::from_text(
            &text,
            &binding(),
            ImportLimits {
                max_bytes: text.len() - 1,
                max_terms: 10
            }
        )
        .is_err()
    );
    assert!(
        PreparedModel::from_text(
            &text,
            &binding(),
            ImportLimits {
                max_bytes: text.len(),
                max_terms: 0
            }
        )
        .is_err()
    );
    let relaxed = || ImportLimits {
        max_bytes: 100000,
        max_terms: 10,
    };
    for broken in [
        text.replace('\n', "\r\n"),
        text.replace("SRE_PREPARED_V1", "SRE_PREPARED_V2"),
        text.replace("features\t1\n", "features\t01\n"),
        format!("{text}\n"),
        text.replace(
            "positive_weight\t3ff0000000000000",
            "positive_weight\t7ff8000000000000",
        ),
    ] {
        assert_ne!(broken, text);
        assert!(PreparedModel::from_text(&broken, &binding(), relaxed()).is_err());
    }
    let mut wrong = binding();
    wrong.manifest_sha256 = "e".repeat(64);
    assert!(PreparedModel::from_text(&text, &wrong, relaxed()).is_err());
    // SOURCE: Saturated probability still has a finite raw logit. This is an
    // artificial core fixture, not a claimed fit/calibration result.
    let mut core = super::Model::from_text(&model.artifact().model_text, relaxed()).unwrap();
    core.intercept = 1000.0;
    core.coefficients.fill(0.0);
    assert_eq!(core.score_row(core.columns(), &[0.0]).unwrap(), 1.0);
    assert_eq!(core.raw_logit_row(core.columns(), &[0.0]).unwrap(), 1000.0);
}

#[test]
fn q0005_import_checks_required_indicator_and_square_masks() {
    let d = data(
        vec![required("x")],
        (0..9).map(|i| vec![Some(i as f64)]).collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[product("x", "x")], binding(), 10).unwrap();
    let mut s = p.snapshot();
    s.terms[0].observed_rows = 8;
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    let mut s = p.snapshot();
    s.terms[0].observed_rows = 0;
    s.terms[0].observed_bases = 0;
    s.terms[0].mean = None;
    s.terms[0].scale = None;
    s.terms[0].disposition = DropReason::AllMissing;
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    let mut s = p.snapshot();
    s.terms[1].observed_rows = 8;
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    let d = data(
        vec![optional("x", "P"), indicator("P")],
        (0..9)
            .map(|i| {
                vec![
                    if i % 2 == 0 { Some(i as f64) } else { None },
                    Some((i % 2) as f64),
                ]
            })
            .collect(),
    );
    let p = FrozenPreprocessor::fit(&d, &manifest(), &[], binding(), 10).unwrap();
    let mut s = p.snapshot();
    s.terms[1].observed_rows = 8;
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
    let mut s = p.snapshot();
    s.terms[1].disposition = DropReason::Constant;
    s.terms[1].mean = Some(0.25);
    s.terms[1].scale = Some(0.0);
    assert!(FrozenPreprocessor::from_snapshot(s, 10).is_err());
}
