//! SOURCE: Own invented fixtures only; every selection is PROPOSED / NOT RUN
//! until its exact native receipt exists. Frozen population strings are metadata.
#![allow(non_snake_case)] // SOURCE: Preserve the nine registered selector names.
use super::*;
use crate::loomlab::sre_search_work::{Clock, StopSignal};

fn binding(fold: &str) -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: registry::PROTOCOL_SHA256.into(),
        registry_sha256: registry::REGISTRY_SHA256.into(),
        manifest_sha256: "c".repeat(64),
        source_sha256: "d".repeat(64),
        fold: fold.into(),
    }
}
fn bindings() -> cv::CvBindings {
    cv::CvBindings::new(
        std::array::from_fn(|i| binding(&format!("cv{i}"))),
        binding("refit"),
    )
    .unwrap()
}
fn dataset(
    meta: &[(&str, u32)],
    one_class: bool,
) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    let mut rows = Vec::new();
    let mut ys = Vec::new();
    let mut values = Vec::new();
    let mut manifest = Vec::new();
    for (index, &(base, n)) in meta.iter().enumerate() {
        manifest.push(PrimaryBase {
            base_instance: base.into(),
            instance: base.into(),
            vertices: n,
        });
        for u in 0..n {
            for v in u + 1..n {
                rows.push(EdgeRow {
                    base_instance: base.into(),
                    instance: base.into(),
                    from: u,
                    to: v,
                });
                ys.push(if !one_class && (u + v + index as u32) % 2 == 0 {
                    EdgeLabel::Some
                } else {
                    EdgeLabel::No
                });
                values.extend([Some(0.0); 64]);
            }
        }
    }
    (
        MaskedDataset::new(variants::feature_columns(), rows, values).unwrap(),
        ys,
        manifest,
    )
}
fn identity_calibration() -> constrained::Calibration {
    constrained::calibrate(
        &constrained::ScalarData::new(
            constrained::InputKind::FrozenRawLogit,
            vec![constrained::ScalarRow {
                base_id: "identity".into(),
                u: 0,
                v: 1,
                x: 0.0,
                y: false,
            }],
        )
        .unwrap(),
    )
    .unwrap()
}
fn tiny_trained(kind: cv::ModelKind) -> Trained {
    let data = constrained::ScalarData::new(
        constrained::InputKind::BaselineScalar,
        vec![
            constrained::ScalarRow {
                base_id: "fit".into(),
                u: 0,
                v: 1,
                x: 0.0,
                y: false,
            },
            constrained::ScalarRow {
                base_id: "fit".into(),
                u: 0,
                v: 2,
                x: 0.0,
                y: true,
            },
        ],
    )
    .unwrap();
    let model = FittedModel::Monotone {
        kind,
        model: constrained::fit_monotone(&data, 1.0).unwrap(),
    };
    let identities = model_identities(
        &model,
        &format!("{}|lambda=1|interactions=off", kind.id()),
        &binding("refit"),
    )
    .unwrap();
    Trained {
        model,
        kind,
        identities,
    }
}
struct Unlimited;
impl Clock for Unlimited {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
fn table() -> features::FeatureTable {
    let mut costs = vec![vec![1u64; 6]; 6];
    for (u, row) in costs.iter_mut().enumerate() {
        row[u] = 0;
    }
    features::FeatureTable::primary(&costs, &mut Unlimited).unwrap()
}
fn toy_batch(zs: &[f64], calibration: &constrained::Calibration) -> PredictionBatch {
    let rows = (0..zs.len())
        .map(|i| EdgeRow {
            base_instance: "toy".into(),
            instance: "toy".into(),
            from: 0,
            to: (i + 1) as u32,
        })
        .collect();
    let data = MaskedDataset::new(
        variants::feature_columns(),
        rows,
        vec![Some(0.0); zs.len() * 64],
    )
    .unwrap();
    let ids = tiny_trained(cv::ModelKind::Nn).identities;
    batch(
        cv::ModelKind::Nn,
        &ids,
        artifact(ArtifactKind::Calibrator, &[b"toy"]).unwrap(),
        calibration,
        &data,
        zs.to_vec(),
        BTreeMap::new(),
    )
    .unwrap()
}

#[test]
fn g08_10_baseline4_lambda_OFF_only_CV() {
    let meta = cv::TRAINING
        .iter()
        .map(|p| (p.base_id, p.n))
        .collect::<Vec<_>>();
    let (data, ys, manifest) = dataset(&meta, false);
    let view = cv::TrainingView::new(cv::DataStage::Training, &data, &ys, &manifest).unwrap();
    for kind in [cv::ModelKind::Nn, cv::ModelKind::AlphaBaseline] {
        let result = train(&view, kind, &bindings());
        assert_eq!(result.ledger.candidates.len(), 4);
        assert!(matches!(result.terminal, TrainingTerminal::Trained(_)));
        for c in &result.ledger.candidates {
            assert_eq!(c.configuration.mode(), variants::InteractionMode::Off);
            assert!(c.folds.iter().all(|f| f.status == cv::FoldStatus::Success));
            assert!(c.folds.iter().all(|f| f.retained_interactions == Some(0)));
        }
        assert_eq!(
            result.ledger.selection.as_ref().unwrap().selected.lambda(),
            cv::Lambda::LOne
        );
        assert!(matches!(result.ledger.refit, cv::RefitStatus::Success(_)));
    }
    assert_eq!(
        cv::configurations(cv::ModelKind::Sre(variants::Variant::Raw)).len(),
        8
    );
    assert!(
        cv::Configuration::new(
            cv::ModelKind::Nn,
            cv::Lambda::LOne,
            variants::InteractionMode::On
        )
        .is_err()
    );
    let mut values = (0..data.rows().len())
        .flat_map(|i| data.row_values(i).unwrap().iter().copied())
        .collect::<Vec<_>>();
    values[57..60].fill(None);
    values[63] = Some(1.0);
    let missing =
        MaskedDataset::new(variants::feature_columns(), data.rows().to_vec(), values).unwrap();
    let view = cv::TrainingView::new(cv::DataStage::Training, &missing, &ys, &manifest).unwrap();
    let result = train(&view, cv::ModelKind::AlphaBaseline, &bindings());
    assert!(matches!(
        result.terminal,
        TrainingTerminal::Unavailable(UnavailableReason::NoEligibleConfiguration)
    ));
    assert!(matches!(result.ledger.refit, cv::RefitStatus::NoEligible));
}

#[test]
fn g08_10_calibration80_once_no_refit() {
    let (data, ys, manifest) = dataset(&CALIBRATION, true);
    assert!(CalibrationView::new(cv::DataStage::Final, &data, &ys, &manifest).is_err());
    assert!(CalibrationView::new(cv::DataStage::Calibration, &data, &ys, &manifest[..79]).is_err());
    let mut wrong = manifest.clone();
    wrong[79].base_instance = "unregistered".into();
    assert!(CalibrationView::new(cv::DataStage::Calibration, &data, &ys, &wrong).is_err());
    let mut optional = (0..data.rows().len())
        .flat_map(|i| data.row_values(i).unwrap().iter().copied())
        .collect::<Vec<_>>();
    optional[57..60].fill(None);
    optional[63] = Some(1.0);
    let missing =
        MaskedDataset::new(variants::feature_columns(), data.rows().to_vec(), optional).unwrap();
    assert!(matches!(
        tiny_trained(cv::ModelKind::AlphaBaseline).calibrate(
            CalibrationView::new(cv::DataStage::Calibration, &missing, &ys, &manifest).unwrap()
        ),
        Err(Error::AlphaUnavailable)
    ));
    let trained = tiny_trained(cv::ModelKind::Nn);
    let mut refuse = |_| constrained::FitSignal::ControlledResourceRefusal;
    let controlled = tiny_trained(cv::ModelKind::Nn)
        .calibrate_with_monitor(
            CalibrationView::new(cv::DataStage::Calibration, &data, &ys, &manifest).unwrap(),
            &mut constrained::FitMonitor::with_observer(&mut refuse),
        )
        .unwrap();
    assert_eq!(
        controlled.frozen.calibration().status(),
        constrained::CalibrationStatus::IdentityResourceRefusal
    );
    let before = trained.identities.clone();
    let result = trained
        .calibrate(CalibrationView::new(cv::DataStage::Calibration, &data, &ys, &manifest).unwrap())
        .unwrap();
    assert_eq!(result.frozen.identities(), &before);
    assert_eq!(
        result.frozen.calibration().status(),
        constrained::CalibrationStatus::IdentityOneClass
    );
    assert_eq!(result.predictions.rows.len(), data.rows().len());
    assert_eq!(
        result
            .predictions
            .rows
            .iter()
            .map(|r| &r.edge.base_instance)
            .collect::<BTreeSet<_>>()
            .len(),
        80
    );
    let t = table();
    let a = result
        .frozen
        .predict_table(cv::DataStage::Final, "toy", "toy", &t)
        .unwrap();
    let b = result
        .frozen
        .predict_table(cv::DataStage::Final, "toy", "toy", &t)
        .unwrap();
    assert_eq!(a.raw_identity, b.raw_identity);
    assert_eq!(a.calibrated_identity, b.calibrated_identity);
    assert_eq!(result.frozen.identities(), &before);
    assert!(
        result
            .frozen
            .predict_table(cv::DataStage::Calibration, "toy", "toy", &t)
            .is_err()
    );
    // SOURCE: Trained was consumed; FrozenModel has no calibration or fit setter.
}

#[test]
fn g08_10_raw_calibrated_loss_Brier_stage_separation() {
    let input = constrained::ScalarData::new(
        constrained::InputKind::FrozenRawLogit,
        vec![
            constrained::ScalarRow {
                base_id: "cal".into(),
                u: 0,
                v: 1,
                x: -4.0,
                y: true,
            },
            constrained::ScalarRow {
                base_id: "cal".into(),
                u: 0,
                v: 2,
                x: 4.0,
                y: false,
            },
        ],
    )
    .unwrap();
    let cal = constrained::calibrate(&input).unwrap();
    assert_eq!(cal.parameters().slope, 0.0);
    let scores = toy_batch(&[-1000.0, 1000.0], &cal);
    let labels = scores
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            (
                r.edge.clone(),
                if i == 0 {
                    EdgeLabel::All
                } else {
                    EdgeLabel::No
                },
            )
        })
        .collect::<Vec<_>>();
    let m = metrics(&scores, &labels).unwrap();
    let m = &m[0];
    assert!(m.log_loss_raw_clipped_nats > 27.0);
    assert!((m.log_loss_calibrated_clipped_nats - 2.0f64.ln()).abs() < 1e-8);
    assert_eq!(m.brier_raw_unclipped, 1.0);
    assert!((m.brier_calibrated_unclipped - 0.25).abs() < 1e-8);
    assert_ne!(scores.raw_identity.kind, scores.calibrated_identity.kind);
    assert_ne!(
        scores.raw_identity.sha256,
        scores.calibrated_identity.sha256
    );
    let mut bad = labels;
    bad[0].1 = EdgeLabel::Unknown;
    assert!(metrics(&scores, &bad).is_err());
}

#[test]
fn g08_10_logit1000_not_recovered_from_probability() {
    let scores = toy_batch(&[-1000.0, 1000.0], &identity_calibration());
    assert_eq!(scores.rows[0].z_raw, -1000.0);
    assert_eq!(scores.rows[1].z_raw, 1000.0);
    assert_eq!(scores.rows[0].p_raw, 0.0);
    assert_eq!(scores.rows[1].p_raw, 1.0);
    assert_eq!(scores.rows[0].z_cal, -1000.0);
    assert_eq!(scores.rows[1].z_cal, 1000.0);
    assert!(
        batch(
            cv::ModelKind::Nn,
            &scores.identities,
            scores.calibrator,
            &identity_calibration(),
            &MaskedDataset::new(
                variants::feature_columns(),
                vec![scores.rows[0].edge.clone()],
                vec![Some(0.0); 64]
            )
            .unwrap(),
            vec![f64::NAN],
            BTreeMap::new()
        )
        .is_err()
    );
}

#[test]
fn g08_10_tie_AP_oneclass_NA_10bins() {
    // SOURCE: Adjacent binary64 values, not multiplication-generated bins.
    // Each exact literal cutpoint belongs to the interval on its right.
    for (i, edge) in [0.1f64, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]
        .into_iter()
        .enumerate()
    {
        for (p, expected) in [
            (f64::from_bits(edge.to_bits() - 1), i),
            (edge, i + 1),
            (f64::from_bits(edge.to_bits() + 1), i + 1),
        ] {
            let m = stage_metrics(&[(p, true)]);
            for (bin, sums) in m.bins.iter().enumerate() {
                assert_eq!(sums.edges, usize::from(bin == expected), "p={p:?}");
            }
            assert_eq!(m.bins[expected].weight, 1.0);
            assert_eq!(m.bins[expected].mean_probability, Some(p));
        }
    }
    for (p, expected) in [(0.0, 0), (1.0, 9)] {
        let m = stage_metrics(&[(p, false)]);
        for (bin, sums) in m.bins.iter().enumerate() {
            assert_eq!(sums.edges, usize::from(bin == expected));
        }
    }
    let m = stage_metrics(&[(0.5, true), (0.5, false), (0.5, true), (0.5, false)]);
    assert_eq!(m.average_precision_or_na, Some(0.5));
    assert_eq!(m.bins[5].edges, 4);
    assert_eq!(m.bins[5].weight, 1.0);
    assert!(m.bins[0].mean_probability.is_none());
    assert_eq!(
        stage_metrics(&[(0.0, false), (1.0, false)]).average_precision_or_na,
        None
    );
    assert_eq!(
        stage_metrics(&[(0.0, true), (1.0, true)]).average_precision_or_na,
        None
    );
    let grid = (0..=10)
        .map(|i| (i as f64 / 10.0, i % 2 == 0))
        .collect::<Vec<_>>();
    let m = stage_metrics(&grid);
    assert_eq!(m.bins.len(), 10);
    assert_eq!(m.bins[9].edges, 2);
    assert!((m.bins.iter().map(|b| b.weight).sum::<f64>() - 1.0).abs() < 1e-14);
    assert!(
        (m.bins
            .iter()
            .map(|b| (b.probability_sum - b.positive_sum).abs())
            .sum::<f64>()
            - m.weighted_absolute_calibration_error)
            .abs()
            < 1e-14
    );
    let (data, ys, _) = dataset(&[("small", 6), ("large", 8)], false);
    let ids = tiny_trained(cv::ModelKind::Nn).identities;
    let p = batch(
        cv::ModelKind::Nn,
        &ids,
        artifact(ArtifactKind::Calibrator, &[b"two-base"]).unwrap(),
        &identity_calibration(),
        &data,
        vec![0.0; data.rows().len()],
        BTreeMap::new(),
    )
    .unwrap();
    let labels = data.rows().iter().cloned().zip(ys).collect::<Vec<_>>();
    let m = metrics(&p, &labels).unwrap();
    assert_eq!(m.len(), 2);
    assert_eq!(
        m.iter().map(|r| r.edges).collect::<BTreeSet<_>>(),
        BTreeSet::from([15, 28])
    );
    assert!(m.iter().all(|r| (r.raw.bins[5].weight - 1.0).abs() < 1e-14));
}

#[test]
fn g08_10_r1_G091_F01_complete_n6_both_stages() {
    // SOURCE: G's exact predecessor witness and invented 15-edge fixture.
    let p = f64::from_bits(0x3feccccccccccccc);
    assert_eq!(p, 0.8999999999999999);
    let two = stage_metrics(&[(p, true), (0.85, false)]);
    assert_eq!(two.bins[8].edges, 2);
    assert_eq!(two.bins[9].edges, 0);
    assert!((two.weighted_absolute_calibration_error - 0.375).abs() < 1e-14);
    assert!((two.brier_unclipped - 0.36625).abs() < 1e-14);
    assert_eq!(two.average_precision_or_na, Some(1.0));

    let (data, _, _) = dataset(&[("G091-invented-n6", 6)], false);
    let ids = tiny_trained(cv::ModelKind::Nn).identities;
    let mut predictions = batch(
        cv::ModelKind::Nn,
        &ids,
        artifact(ArtifactKind::Calibrator, &[b"G091-metric-fixture"]).unwrap(),
        &identity_calibration(),
        &data,
        vec![0.0; 15],
        BTreeMap::new(),
    )
    .unwrap();
    // SOURCE: Explicit metric-seam values, not a model/inference identity claim.
    // The five unit predictions plus edge01 are positive; the others negative.
    let unit_edges = [(0, 5), (1, 2), (2, 3), (3, 4), (4, 5)];
    let mut labels = Vec::new();
    for row in &mut predictions.rows {
        let pair = (row.edge.from, row.edge.to);
        let (probability, label) = if pair == (0, 1) {
            (p, EdgeLabel::Some)
        } else if pair == (0, 2) {
            (0.85, EdgeLabel::No)
        } else if unit_edges.contains(&pair) {
            (1.0, EdgeLabel::All)
        } else {
            (0.0, EdgeLabel::No)
        };
        row.p_raw = probability;
        row.p_cal = probability;
        labels.push((row.edge.clone(), label));
    }
    let result = metrics(&predictions, &labels).unwrap();
    assert_eq!(result.len(), 1);
    let m = &result[0];
    assert_eq!((m.edges, m.positive, m.negative), (15, 6, 9));
    for stage in [&m.raw, &m.calibrated] {
        assert_eq!(stage.bins[0].edges, 8);
        assert_eq!(stage.bins[8].edges, 2);
        assert_eq!(stage.bins[9].edges, 5);
        assert!((stage.bins[8].weight - 2.0 / 15.0).abs() < 1e-14);
        assert!((stage.bins[8].mean_probability.unwrap() - 0.875).abs() < 1e-14);
        assert!((stage.bins[8].observed_rate.unwrap() - 0.5).abs() < 1e-14);
        assert!((stage.weighted_absolute_calibration_error - 0.05).abs() < 1e-14);
        for bin in &stage.bins[1..8] {
            assert_eq!(bin.edges, 0);
            assert_eq!((bin.mean_probability, bin.observed_rate), (None, None));
        }
        assert!((stage.bins.iter().map(|b| b.weight).sum::<f64>() - 1.0).abs() < 1e-14);
    }
    // SOURCE: Raw/calibrated bins are independent at an exact edge, too.
    predictions.rows[0].p_cal = 0.9;
    let separated = metrics(&predictions, &labels).unwrap();
    assert_eq!(separated[0].raw.bins[8].edges, 2);
    assert_eq!(separated[0].calibrated.bins[8].edges, 1);
    assert_eq!(separated[0].calibrated.bins[9].edges, 6);
    assert!((separated[0].raw.weighted_absolute_calibration_error - 0.05).abs() < 1e-14);
    assert!(
        (separated[0].calibrated.weighted_absolute_calibration_error - 0.06333333333333333).abs()
            < 1e-14
    );

    // SOURCE: AP groups identical original scores, without loss clipping or a
    // rounded threshold; values adjacent to 0.5 remain distinct.
    let edge = 0.5f64;
    let adjacent = [
        (f64::from_bits(edge.to_bits() - 1), true),
        (edge, false),
        (f64::from_bits(edge.to_bits() + 1), true),
    ];
    assert!((average_precision(&adjacent).unwrap() - 5.0 / 6.0).abs() < 1e-14);
    for edge in [LOSS_EPSILON, 1.0 - LOSS_EPSILON] {
        for p in [
            f64::from_bits(edge.to_bits() - 1),
            edge,
            f64::from_bits(edge.to_bits() + 1),
        ] {
            let m = stage_metrics(&[(p, false)]);
            assert_eq!(m.brier_unclipped, p.powi(2));
            let q = p.clamp(LOSS_EPSILON, 1.0 - LOSS_EPSILON);
            assert_eq!(m.log_loss_clipped_nats, -(1.0 - q).ln());
        }
    }
}

#[test]
fn g08_10_union_not_intersection_full_trivial() {
    let t = table();
    let ranks = RowRanking::from_features(Method::Nn, "toy", &t, None).unwrap();
    let mask = CandidateMask::from_ranking(&ranks, 2).unwrap();
    let mut union = 0;
    let mut intersection = 0;
    for u in 0..6 {
        for v in u + 1..6 {
            let a = ranks.rows[u][..2].iter().any(|r| r.0 == v);
            let b = ranks.rows[v][..2].iter().any(|r| r.0 == u);
            assert_eq!(mask.allowed[u * 6 + v], a || b);
            union += usize::from(a || b);
            intersection += usize::from(a && b);
        }
    }
    assert!(union > intersection);
    assert_eq!(mask.actual_edges, union);
    assert!(!mask.full_trivial);
    assert_eq!(mask.cutoff_ties.len(), 6);
    assert!(
        mask.cutoff_ties
            .iter()
            .all(|r| r.tied_neighbors == 5 && r.selected_from_tie == 2)
    );
    let full = CandidateMask::from_ranking(&ranks, 8).unwrap();
    assert_eq!(full.actual_edges, 15);
    assert_eq!(full.density, 1.0);
    assert!(full.full_trivial);
    assert_eq!(full.degree_summary(), (5, 5.0, 5));
    assert!(CandidateMask::from_ranking(&ranks, 3).is_err());
    let labels = (0..6)
        .flat_map(|u| (u + 1..6).map(move |v| (u, v, EdgeLabel::Some)))
        .collect::<Vec<_>>();
    let r = recall(&full, &labels).unwrap();
    assert_eq!(r.union_recall, Some(1.0));
    assert_eq!(r.mandatory_denominator, 0);
    assert_eq!(r.mandatory_recall, None);
}

#[test]
fn g08_10_model_alpha_NN_neighbor_ID_ties() {
    let t = table();
    let nn = RowRanking::from_features(Method::Nn, "toy", &t, None).unwrap();
    let alpha = RowRanking::from_features(Method::AlphaBaseline, "toy", &t, None).unwrap();
    assert_eq!(nn.rows()[0], vec![1, 2, 3, 4, 5]);
    let features::ExactGroup::Alpha { baseline, .. } =
        t.exact_group(features::OptionalGroup::Alpha).unwrap()
    else {
        panic!("alpha")
    };
    let exact = baseline.candidate_lists(5).unwrap();
    for u in 0..6 {
        assert_eq!(
            alpha.rows()[u],
            exact[u]
                .iter()
                .map(|r| r.neighbor as usize)
                .collect::<Vec<_>>()
        );
    }
    let data = {
        let mut rows = Vec::new();
        let mut values = Vec::new();
        for row in t.rows() {
            let [u, v] = row.endpoints();
            rows.push(EdgeRow {
                base_instance: "toy".into(),
                instance: "toy".into(),
                from: u as u32,
                to: v as u32,
            });
            values.extend_from_slice(row.values());
        }
        MaskedDataset::new(variants::feature_columns(), rows, values).unwrap()
    };
    let ids = tiny_trained(cv::ModelKind::Nn).identities;
    let logits = data
        .rows()
        .iter()
        .map(|r| 28.0 + r.to as f64 / 10.0)
        .collect::<Vec<_>>();
    let p = batch(
        cv::ModelKind::Sre(variants::Variant::Full),
        &ids,
        artifact(ArtifactKind::Calibrator, &[b"identity"]).unwrap(),
        &identity_calibration(),
        &data,
        logits,
        BTreeMap::from([("toy".into(), cost_digest(t.raw().costs()).unwrap())]),
    )
    .unwrap();
    let learned = RowRanking::from_features(
        Method::Learned(variants::Variant::Full),
        "toy",
        &t,
        Some(&p),
    )
    .unwrap();
    assert_eq!(learned.rows()[0], vec![5, 4, 3, 2, 1]);
    assert!(p.rows.iter().all(|r| r.p_cal > 1.0 - LOSS_EPSILON));
    let none = RowRanking::from_features(Method::None, "toy", &t, None).unwrap();
    assert_eq!(none.method.id(), "NONE");
    assert_eq!(none.rows(), nn.rows());
    let random = RowRanking::from_features(Method::Random, "toy", &t, None).unwrap();
    // SOURCE: Expected row is filled from independent Python hashlib fixture.
    assert_eq!(random.rows()[0], vec![1, 2, 3, 5, 4]);
    let labels = (0..6)
        .flat_map(|u| {
            (u + 1..6).map(move |v| {
                (
                    u,
                    v,
                    if (u + v) % 2 == 0 {
                        EdgeLabel::Some
                    } else {
                        EdgeLabel::No
                    },
                )
            })
        })
        .collect::<Vec<_>>();
    assert!(
        baseline_ranking_average_precision(Method::Nn, "toy", &t, &labels)
            .unwrap()
            .is_some()
    );
    assert!(
        baseline_ranking_average_precision(Method::AlphaBaseline, "toy", &t, &labels)
            .unwrap()
            .is_some()
    );
}

#[test]
fn g08_10_unavailable_model_null_series_descriptive_NN() {
    for reason in [
        UnavailableReason::NoEligibleConfiguration,
        UnavailableReason::SelectedRefitFailed,
    ] {
        let missing = missing_prediction(reason);
        assert_eq!(missing.reason, reason);
        assert!(missing.raw_series.is_none());
        assert!(missing.calibrated_series.is_none());
        assert!(!missing.learned_success);
        assert_eq!(missing.deployment_fallback_id, "NN");
    }
    let t = table();
    assert!(
        RowRanking::from_features(Method::Learned(variants::Variant::Full), "toy", &t, None)
            .is_err()
    );
    assert!(RowRanking::from_features(Method::Nn, "toy", &t, None).is_ok());
}

#[test]
fn g08_10_OPT_admission_and_mask_identity() {
    let t = table();
    let costs = t.raw().costs();
    let rank = RowRanking::from_features(Method::Nn, "toy", &t, None).unwrap();
    let full = CandidateMask::from_ranking(&rank, 8).unwrap();
    let limits = restricted::Limits {
        max_table_bytes: usize::MAX,
        max_work: u64::MAX,
        time_limit: None,
    };
    let missing = containment(costs, &full, None, limits).unwrap();
    assert_eq!(
        missing.survival,
        restricted::Survival::Unknown(restricted::UnknownReason::MissingGlobalOptimum)
    );
    let matrix = crate::loomlab::representation::SymmetricDistanceMatrix {
        city_count: 6,
        upper_triangle: vec![1; 15].into_boxed_slice(),
        content_hash: catalog::hash_matrix(6, &[1; 15]),
    };
    let separate = exact::held_karp(&matrix).unwrap();
    assert_eq!(separate.cost, 6);
    assert!(AdmittedOptimum::from_separate_exact_result(costs, &separate, [0; 32]).is_err());
    let admitted = AdmittedOptimum::from_separate_exact_result(costs, &separate, [1; 32]).unwrap();
    let ok = containment(costs, &full, Some(&admitted), limits).unwrap();
    assert_eq!(ok.survival, restricted::Survival::One);
    assert_eq!(ok.identity, Some(full.identity));
    assert!(ok.complete_dp);
    let low = restricted::Limits {
        max_table_bytes: 0,
        ..limits
    };
    assert!(matches!(
        containment(costs, &full, Some(&admitted), low)
            .unwrap()
            .survival,
        restricted::Survival::Unknown(_)
    ));
    let bad = AdmittedOptimum {
        reference: restricted::OptimumReference {
            cost: 7,
            ..admitted.reference
        },
    };
    assert!(matches!(
        containment(costs, &full, Some(&bad), limits)
            .unwrap()
            .survival,
        restricted::Survival::CorrectnessStop(restricted::StopReason::RestrictedBelowGlobal { .. })
    ));
    let foreign = AdmittedOptimum {
        reference: restricted::OptimumReference {
            costs: restricted::Digest([9; 32]),
            ..admitted.reference
        },
    };
    assert_eq!(
        containment(costs, &full, Some(&foreign), limits)
            .unwrap()
            .survival,
        restricted::Survival::CorrectnessStop(restricted::StopReason::OptimumIdentityMismatch)
    );
}
