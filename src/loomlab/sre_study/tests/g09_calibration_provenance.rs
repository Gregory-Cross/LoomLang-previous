//! PROPOSED: Own G09-03 calibration/provenance controls; NOT RUN until receipts.
//! SOURCE: Test-only private view uses two invented n3 QUAL bases. Public exact80
//! admission remains unchanged and is explicitly refused for these fixtures.
use super::super::cv::g09_provenance_tests::{binding, tiny_sre};
use super::*;
use crate::loomlab::sre_model::preprocess::FeatureKind;

fn trained() -> Trained {
    let kind = cv::ModelKind::Sre(variants::Variant::Full);
    let model = FittedModel::Sre(tiny_sre());
    let config =
        cv::Configuration::new(kind, cv::Lambda::LOne, variants::InteractionMode::On).unwrap();
    let identities = model_identities(&model, &config.id(), &binding("refit")).unwrap();
    Trained {
        model,
        kind,
        identities,
    }
}
fn calibration_data(flip: bool) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    let features = variants::feature_columns();
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    let mut manifest = Vec::new();
    for base in 0..2 {
        let id = format!("QUAL-G09-CAL-{base}");
        manifest.push(PrimaryBase {
            base_instance: id.clone(),
            instance: id.clone(),
            vertices: 3,
        });
        for (i, (u, v)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
            rows.push(EdgeRow {
                base_instance: id.clone(),
                instance: id.clone(),
                from: u,
                to: v,
            });
            values.extend(features.iter().enumerate().map(|(j, c)| {
                Some(if c.kind == FeatureKind::MissingIndicator {
                    0.0
                } else {
                    ((i + base * 3 + j + 1) % 7) as f64
                })
            }));
            labels.push(if ((i + base) % 2 == 0) ^ flip {
                EdgeLabel::Some
            } else {
                EdgeLabel::No
            });
        }
    }
    (
        MaskedDataset::new(features, rows, values).unwrap(),
        labels,
        manifest,
    )
}
fn core(model: &FittedModel) -> serde_json::Value {
    let FittedModel::Sre(m) = model else {
        panic!("QUAL SRE fixture required")
    };
    let s = m.model().preprocessing().snapshot();
    serde_json::json!({"model": m.model().to_text(), "scaler": preprocessing_text(&s),
        "drop": format!("{:?}", s.terms.iter().map(|t| (&t.name, &t.disposition)).collect::<Vec<_>>()),
        "products": format!("{:?}", s.terms.iter().filter(|t| matches!(t.expression,
            TermExpression::Product(..))).collect::<Vec<_>>()),
        "config": cv::Configuration::new(cv::ModelKind::Sre(variants::Variant::Full),
            cv::Lambda::LOne, variants::InteractionMode::On).unwrap().id(),
        "cv_ledger": "QUAL direct tiny refit fixture; actual CV run NOT RUN"})
}
#[test]
fn g09_03_calibration_changes_only_calibrator() {
    let first = trained();
    let second = trained();
    let before = core(&first.model);
    assert_eq!(before, core(&second.model));
    let identities = first.identities.clone();
    let (a, ya, _) = calibration_data(false);
    let (b, yb, _) = calibration_data(true);
    let a = first
        .calibrate(CalibrationView {
            data: &a,
            labels: &ya,
        })
        .unwrap();
    let b = second
        .calibrate(CalibrationView {
            data: &b,
            labels: &yb,
        })
        .unwrap();
    assert_eq!(a.frozen.identities(), &identities);
    assert_eq!(b.frozen.identities(), &identities);
    assert_eq!(core(a.frozen.fitted_model()), before);
    assert_eq!(core(b.frozen.fitted_model()), before);
    assert_ne!(
        a.frozen.calibrator_identity(),
        b.frozen.calibrator_identity()
    );
    assert_eq!(a.predictions.rows().len(), 6);
    assert_eq!(b.predictions.rows().len(), 6);
    println!(
        "G09_CALIBRATION_ARTIFACTS {}",
        serde_json::json!({
            "claim": "SOURCE tiny QUAL fixture; private test view; public study admission NOT RUN",
            "core": before, "core_after": core(a.frozen.fitted_model()),
            "calibrator": format!("{:?}", a.frozen.calibrator_identity()),
            "other_calibrator": format!("{:?}", b.frozen.calibrator_identity()),
            "identities": format!("{identities:?}"),
            "status": a.frozen.calibration().status().as_str(),
            "other_status": b.frozen.calibration().status().as_str()
        })
    );
}
#[test]
fn g09_03_public_phase_and_frozen_identity_refusals() {
    let (data, labels, manifest) = calibration_data(false);
    for stage in [
        cv::DataStage::Training,
        cv::DataStage::SolverValidation,
        cv::DataStage::Final,
    ] {
        assert!(matches!(
            CalibrationView::new(stage, &data, &labels, &manifest),
            Err(Error::Input("calibration stage"))
        ));
    }
    assert!(CalibrationView::new(cv::DataStage::Calibration, &data, &labels, &manifest).is_err());
    let m = trained();
    let c =
        cv::Configuration::new(m.kind, cv::Lambda::LOne, variants::InteractionMode::On).unwrap();
    for field in 0..6 {
        let mut changed = binding("refit");
        match field {
            0 => changed.protocol.push('x'),
            1 => changed.protocol_sha256 = "e".repeat(64),
            2 => changed.registry_sha256 = "e".repeat(64),
            3 => changed.manifest_sha256 = "e".repeat(64),
            4 => changed.source_sha256 = "e".repeat(64),
            _ => changed.fold = "cv0".into(),
        }
        assert_ne!(
            model_identities(&m.model, &c.id(), &changed).unwrap(),
            m.identities
        );
    }
    let changed_config =
        cv::Configuration::new(m.kind, cv::Lambda::L1, variants::InteractionMode::On).unwrap();
    assert_ne!(
        model_identities(&m.model, &changed_config.id(), &binding("refit")).unwrap(),
        m.identities
    );
}
