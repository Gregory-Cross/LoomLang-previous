//! PROPOSED: Own G09-03 QUAL controls; NOT RUN until exact native receipts.
//! SOURCE: Numeric fixtures use QUAL IDs and invented n3 values, never study costs.
use super::*;
use crate::loomlab::sre_model::preprocess::{FeatureColumn, FeatureKind, PreparedArtifact};
use crate::loomlab::sre_model::{EdgeRow, ImportLimits, Interaction};

pub(crate) fn binding(fold: &str) -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: super::super::registry::PROTOCOL_SHA256.into(),
        registry_sha256: super::super::registry::REGISTRY_SHA256.into(),
        manifest_sha256: "c".repeat(64),
        source_sha256: "d".repeat(64),
        fold: fold.into(),
    }
}
fn tiny(changed: Option<usize>) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    let features = [
        ("x", "R", FeatureKind::Required),
        ("y", "R", FeatureKind::Required),
        ("constant", "R", FeatureKind::Required),
        ("optional", "P", FeatureKind::Optional),
        ("missing", "P", FeatureKind::MissingIndicator),
    ]
    .into_iter()
    .map(|(name, group, kind)| FeatureColumn {
        name: name.into(),
        group: group.into(),
        kind,
    })
    .collect();
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    let mut manifest = Vec::new();
    for base in 0..8 {
        let id = format!("QUAL-G09-{base}");
        manifest.push(PrimaryBase {
            base_instance: id.clone(),
            instance: format!("{id}-primary"),
            vertices: 3,
        });
        for (edge, (u, v)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
            let altered = changed == Some(base % 4);
            let missing = (base + edge) % 3 == 0;
            let x = (base * 3 + edge) as f64;
            rows.push(EdgeRow {
                base_instance: id.clone(),
                instance: format!("{id}-primary"),
                from: u,
                to: v,
            });
            values.extend([
                Some(x + if altered { 1000.0 } else { 0.0 }),
                Some((edge * edge + base) as f64),
                Some(if altered { 9.0 } else { 1.0 }),
                if missing { None } else { Some(x * x + 2.0) },
                Some(if missing { 1.0 } else { 0.0 }),
            ]);
            labels.push(if ((edge + base) % 2 == 0) ^ altered {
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
fn interactions() -> Vec<Interaction> {
    vec![
        Interaction {
            name: "x_X_y".into(),
            left: "x".into(),
            right: "y".into(),
        },
        Interaction {
            name: "x_X_optional".into(),
            left: "x".into(),
            right: "optional".into(),
        },
    ]
}
fn fit(
    data: &MaskedDataset,
    labels: &[EdgeLabel],
    manifest: &[PrimaryBase],
    fold: usize,
) -> PreparedModel {
    let trained = manifest
        .iter()
        .enumerate()
        .filter(|(i, _)| i % 4 != fold)
        .map(|(_, b)| b.clone())
        .collect::<Vec<_>>();
    let fit = PreparedFit::fit(
        data,
        labels,
        &trained,
        &interactions(),
        binding(&format!("cv{fold}")),
        1.0,
        7,
    )
    .unwrap();
    assert!(fit.report().converged);
    assert_eq!(fit.preprocessing().snapshot().training_bases, 6);
    assert_eq!(fit.preprocessing().snapshot().training_rows, 18);
    fit.into_model().unwrap()
}
#[test]
fn g09_03_four_fold_train_only_perturbation() {
    let (original, labels, manifest) = tiny(None);
    for fold in 0..4 {
        let (changed, altered_labels, changed_manifest) = tiny(Some(fold));
        assert_eq!(manifest, changed_manifest);
        let a = fit(&original, &labels, &manifest, fold);
        let b = fit(&changed, &altered_labels, &manifest, fold);
        assert_eq!(a.artifact(), b.artifact());
        assert_eq!(a.to_text(), b.to_text());
        let snapshot = a.preprocessing().snapshot();
        assert!(
            snapshot
                .terms
                .iter()
                .any(|t| t.disposition == DropReason::Constant)
        );
        assert!(
            snapshot
                .terms
                .iter()
                .any(|t| matches!(t.expression, TermExpression::Product(..)))
        );
        let i = fold * 3;
        assert_ne!(labels[i], altered_labels[i]);
        let za = a
            .raw_logit_row(original.features(), original.row_values(i).unwrap())
            .unwrap()
            .0;
        let zb = b
            .raw_logit_row(changed.features(), changed.row_values(i).unwrap())
            .unwrap()
            .0;
        assert_ne!(za.to_bits(), zb.to_bits());
        let loss_a = raw_logit_loss(za, labels[i] != EdgeLabel::No).unwrap();
        let loss_b = raw_logit_loss(zb, altered_labels[i] != EdgeLabel::No).unwrap();
        assert_ne!(loss_a.to_bits(), loss_b.to_bits());
        println!(
            "G09_FOLD_SNAPSHOT {}",
            serde_json::json!({
                "claim": "SOURCE tiny QUAL only", "fold": fold,
                "training_bases": snapshot.training_bases, "training_rows": snapshot.training_rows,
                "snapshot": format!("{snapshot:?}"), "model_text": a.to_text(),
                "heldout_logit_before": za, "heldout_logit_after": zb,
                "heldout_loss_before": loss_a, "heldout_loss_after": loss_b,
                "manifest": format!("{manifest:?}"), "columns": format!("{:?}", original.features())
            })
        );
    }
}
#[test]
fn g09_03_sibling_incomplete_unknown_and_import_binding_refuse() {
    let (data, labels, manifest) = tiny(None);
    let build = |rows: Vec<EdgeRow>, values: Vec<Option<f64>>| {
        MaskedDataset::new(data.features().to_vec(), rows, values).unwrap()
    };
    let all_values = (0..data.rows().len())
        .flat_map(|i| data.row_values(i).unwrap().iter().copied())
        .collect::<Vec<_>>();
    let check = |d: &MaskedDataset, y: &[EdgeLabel]| {
        assert!(
            PreparedFit::fit(d, y, &manifest, &interactions(), binding("refit"), 1.0, 7).is_err()
        );
    };
    let mut sibling = data.rows().to_vec();
    sibling[0].instance.push_str("-sibling");
    check(&build(sibling, all_values.clone()), &labels);
    check(
        &build(data.rows()[1..].to_vec(), all_values[5..].to_vec()),
        &labels[1..],
    );
    let mut unknown = labels.clone();
    unknown[0] = EdgeLabel::Unknown;
    check(&data, &unknown);
    let model = fit(&data, &labels, &manifest, 0);
    let artifact: PreparedArtifact = model.artifact();
    for field in 0..6 {
        let mut expected = artifact.preprocessing.binding.clone();
        match field {
            0 => expected.protocol.push('x'),
            1 => expected.protocol_sha256 = "e".repeat(64),
            2 => expected.registry_sha256 = "e".repeat(64),
            3 => expected.manifest_sha256 = "e".repeat(64),
            4 => expected.source_sha256 = "e".repeat(64),
            _ => expected.fold = "cv-other".into(),
        }
        assert!(
            PreparedModel::from_artifact(
                artifact.clone(),
                &expected,
                ImportLimits {
                    max_bytes: 1_000_000,
                    max_terms: 100
                }
            )
            .is_err()
        );
    }
    // SOURCE: Public registered controller refuses tiny QUAL data; no full study
    // fit is substituted for the separately authorized end-to-end rehearsal.
    assert!(matches!(
        TrainingView::new(DataStage::Training, &data, &labels, &manifest),
        Err(Integrity::Population)
    ));
    for stage in [
        DataStage::Calibration,
        DataStage::SolverValidation,
        DataStage::Final,
    ] {
        assert!(matches!(
            TrainingView::new(stage, &data, &labels, &manifest),
            Err(Integrity::WrongStage)
        ));
    }
}
fn ledger() -> Vec<CandidateLedger> {
    configurations(ModelKind::Nn)
        .into_iter()
        .map(|configuration| {
            let loss = match configuration.lambda() {
                Lambda::L001 => 1.0,
                Lambda::L01 => 1.0 + 0.75e-8,
                Lambda::L1 => 1.0 + 1.5e-8,
                Lambda::LOne => 1.0 + 4.0e-8,
            };
            let folds = std::array::from_fn(|fold| FoldRecord {
                status: FoldStatus::Success,
                retained_interactions: Some(0),
                capacity: None,
                capacity_pairs: vec![],
                oof: Some(OofLedger {
                    predictions: vec![],
                    bases: TRAINING
                        .iter()
                        .filter(|p| p.fold as usize == fold)
                        .map(|p| BaseLoss {
                            base_id: p.base_id.into(),
                            edges: (p.n * (p.n - 1) / 2) as usize,
                            mean_loss: loss,
                        })
                        .collect(),
                }),
            });
            CandidateLedger {
                configuration,
                folds,
            }
        })
        .collect()
}
#[test]
fn g09_03_global_band_canonical_and_failure_ledger() {
    // SOURCE: Invented loss summaries over public metadata, no fitted study row.
    let original = ledger();
    let s = select(&original).unwrap().unwrap();
    assert_eq!(s.selected.lambda(), Lambda::L01);
    assert_eq!(s.eligible_band.len(), 2);
    let mut reversed = original.clone();
    reversed.reverse();
    assert_eq!(select(&reversed).unwrap().unwrap(), s);
    let mut failed = original.clone();
    for c in &mut failed {
        c.folds[0].status = FoldStatus::Failed(LocalFailure::new(LocalKind::Numerical, "QUAL"));
        c.folds[0].oof = None;
        for f in &mut c.folds[1..] {
            f.status = FoldStatus::NotAttempted(NotAttempted::PriorFoldFailed);
            f.oof = None;
        }
    }
    let preserved = failed.clone();
    assert_eq!(select(&failed).unwrap(), None);
    assert_eq!(failed, preserved);
    let mut stopped = original;
    stopped[1].folds[0].status = FoldStatus::Stopped(Integrity::FrozenInference);
    stopped[1].folds[0].oof = None;
    stopped[2].folds[1].status = FoldStatus::NotAttempted(NotAttempted::GlobalStop);
    stopped[2].folds[1].oof = None;
    let preserved = stopped.clone();
    assert_eq!(select(&stopped), Err(Integrity::FrozenInference));
    assert_eq!(stopped, preserved);
}
// SOURCE: Test-only fixture seam for the actual calibration consumer. No public
// TrainingView admission is bypassed in production; no real population is fitted.
pub(crate) fn tiny_sre() -> PreparedSreModel {
    let columns = variants::feature_columns();
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    let mut manifest = Vec::new();
    for base in 0..2 {
        let id = format!("QUAL-G09-SRE-{base}");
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
            values.extend(columns.iter().enumerate().map(|(j, c)| {
                Some(if c.kind == FeatureKind::MissingIndicator {
                    0.0
                } else {
                    ((i + base * 3 + j) % 7) as f64
                })
            }));
            labels.push(if (i + base) % 2 == 0 {
                EdgeLabel::Some
            } else {
                EdgeLabel::No
            });
        }
    }
    let partition = TrainingPartition {
        data: MaskedDataset::new(columns, rows, values).unwrap(),
        labels,
        manifest,
    };
    let config = Configuration::new(
        ModelKind::Sre(variants::Variant::Full),
        Lambda::LOne,
        InteractionMode::On,
    )
    .unwrap();
    let success = PreparedSreBackend
        .fit(
            AttemptStage::Refit,
            &config,
            &partition,
            &binding("refit"),
            &mut AttemptBudget::registered(),
        )
        .unwrap_or_else(|e| panic!("QUAL fit: {e:?}"));
    assert!(success.receipt.converged);
    success.model
}

#[derive(Default)]
struct QualificationBackend {
    calls: Vec<(AttemptStage, String)>,
    all_unavailable: bool,
    global_refit: bool,
}
impl FitBackend for QualificationBackend {
    type Model = ();
    fn fit(
        &mut self,
        stage: AttemptStage,
        configuration: &Configuration,
        _training: &TrainingPartition,
        binding: &TransformBinding,
        _budget: &mut AttemptBudget,
    ) -> Result<FitSuccess<()>, BackendFailure> {
        self.calls.push((stage, configuration.id()));
        // SOURCE: No optimizer or numerical fit is called by this backend.
        if stage == AttemptStage::Refit && self.global_refit {
            return Err(BackendFailure::Global(Integrity::FrozenInference));
        }
        if self.all_unavailable || stage == AttemptStage::Refit {
            return Err(BackendFailure::Unavailable(LocalFailure::new(
                LocalKind::Numerical,
                "QUAL injected unavailable attempt",
            )));
        }
        Ok(FitSuccess {
            model: (),
            receipt: FitReceipt {
                binding: binding.clone(),
                converged: true,
                finite_optimizer_state: true,
                retained_interactions: 0,
                capacity: None,
                capacity_pairs: vec![],
            },
        })
    }
    fn raw_logits(&mut self, _: &(), held_out: &MaskedDataset) -> Result<Vec<f64>, Integrity> {
        Ok(vec![0.0; held_out.rows().len()])
    }
}
#[test]
fn g09_03_actual_controller_refit_once_no_runner_up() {
    // SOURCE: Only the public identity/edge census uses registered strings.
    // All values/labels/logits are fabricated QUAL constants; the mock performs
    // zero numerical fits, graph generation, teacher calls or study operations.
    let mut rows = Vec::new();
    let mut manifest = Vec::new();
    for p in TRAINING {
        manifest.push(PrimaryBase {
            base_instance: p.base_id.into(),
            instance: format!("QUAL-primary-{}", manifest.len()),
            vertices: p.n,
        });
        let instance = manifest.last().unwrap().instance.clone();
        for u in 0..p.n {
            for v in u + 1..p.n {
                rows.push(EdgeRow {
                    base_instance: p.base_id.into(),
                    instance: instance.clone(),
                    from: u,
                    to: v,
                });
            }
        }
    }
    assert_eq!(rows.len(), TRAINING_EDGES);
    let labels = vec![EdgeLabel::No; rows.len()];
    let data = MaskedDataset::new(
        vec![FeatureColumn {
            name: "qual_constant".into(),
            group: "QUAL".into(),
            kind: FeatureKind::Required,
        }],
        rows,
        vec![Some(0.0); TRAINING_EDGES],
    )
    .unwrap();
    let view = TrainingView::new(DataStage::Training, &data, &labels, &manifest).unwrap();
    let bindings = CvBindings::new(
        std::array::from_fn(|i| binding(&format!("cv{i}"))),
        binding("refit"),
    )
    .unwrap();
    for global in [false, true] {
        let mut backend = QualificationBackend {
            global_refit: global,
            ..Default::default()
        };
        let outcome = run(&view, ModelKind::Nn, &bindings, &mut backend);
        assert_eq!(backend.calls.len(), 17);
        let refits = backend
            .calls
            .iter()
            .filter(|(s, _)| *s == AttemptStage::Refit)
            .collect::<Vec<_>>();
        assert_eq!(refits.len(), 1);
        let selected = outcome.ledger.selection.as_ref().unwrap();
        assert_eq!(selected.selected.lambda(), Lambda::LOne);
        assert_eq!(refits[0].1, selected.selected.id());
        assert!(outcome.ledger.candidates.iter().all(|c| {
            c.folds
                .iter()
                .all(|f| f.status == FoldStatus::Success && f.oof.is_some())
        }));
        if global {
            assert!(matches!(
                outcome.terminal,
                Terminal::GlobalStop(Integrity::FrozenInference)
            ));
            assert_eq!(
                outcome.ledger.refit,
                RefitStatus::Stopped(Integrity::FrozenInference)
            );
        } else {
            assert!(matches!(outcome.terminal, Terminal::RefitFailed));
            assert!(matches!(outcome.ledger.refit, RefitStatus::Failed(_)));
        }
    }
    let mut backend = QualificationBackend {
        all_unavailable: true,
        ..Default::default()
    };
    let outcome = run(&view, ModelKind::Nn, &bindings, &mut backend);
    assert!(matches!(outcome.terminal, Terminal::NoEligible));
    assert_eq!(outcome.ledger.refit, RefitStatus::NoEligible);
    assert_eq!(backend.calls.len(), 4);
    assert!(
        backend
            .calls
            .iter()
            .all(|(s, _)| *s == AttemptStage::Fold(0))
    );
    for candidate in &outcome.ledger.candidates {
        assert!(matches!(candidate.folds[0].status, FoldStatus::Failed(_)));
        assert!(
            candidate.folds[1..]
                .iter()
                .all(|f| f.status == FoldStatus::NotAttempted(NotAttempted::PriorFoldFailed))
        );
    }
}
