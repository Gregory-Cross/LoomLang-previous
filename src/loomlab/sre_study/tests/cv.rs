//! SOURCE: Own synthetic qualification controls. Registered strings are metadata;
//! every feature/label/logit here is fabricated, with no study graph/outcome.
use super::*;
use crate::loomlab::sre_model::EdgeRow;
use crate::loomlab::sre_model::preprocess::{FeatureColumn, FeatureKind, FrozenPreprocessor};

fn binding(fold: &str) -> TransformBinding {
    TransformBinding {
        protocol: "SRE-EVAL-0037-R1".into(),
        protocol_sha256: "a".repeat(64),
        registry_sha256: "b".repeat(64),
        manifest_sha256: "c".repeat(64),
        source_sha256: "d".repeat(64),
        fold: fold.into(),
    }
}
fn bindings() -> CvBindings {
    CvBindings::new(
        std::array::from_fn(|i| binding(&format!("cv{i}"))),
        binding("refit"),
    )
    .unwrap()
}
fn fixture(changed_fold: Option<u8>) -> (MaskedDataset, Vec<EdgeLabel>, Vec<PrimaryBase>) {
    let features = vec![FeatureColumn {
        name: "toy".into(),
        group: "RAW".into(),
        kind: FeatureKind::Required,
    }];
    let mut rows = Vec::new();
    let mut labels = Vec::new();
    let mut values = Vec::new();
    let mut manifest = Vec::new();
    for p in TRAINING {
        manifest.push(PrimaryBase {
            base_instance: p.base_id.into(),
            instance: p.base_id.into(),
            vertices: p.n,
        });
        for u in 0..p.n {
            for v in u + 1..p.n {
                rows.push(EdgeRow {
                    base_instance: p.base_id.into(),
                    instance: p.base_id.into(),
                    from: u,
                    to: v,
                });
                labels.push(if (u + v) % 2 == 0 {
                    EdgeLabel::No
                } else {
                    EdgeLabel::All
                });
                values.push(Some(
                    (p.index as u32 + u + v) as f64
                        + if changed_fold == Some(p.fold) {
                            10000.0
                        } else {
                            0.0
                        },
                ));
            }
        }
    }
    (
        MaskedDataset::new(features, rows, values).unwrap(),
        labels,
        manifest,
    )
}
#[derive(Clone)]
struct Call {
    stage: AttemptStage,
    id: String,
    bases: Vec<String>,
    mean: Option<f64>,
}
#[derive(Default)]
struct Mock {
    calls: Vec<Call>,
    fail: Option<String>,
    all_fail: bool,
    refit_fail: bool,
    global_refit: bool,
    bad_prediction: bool,
    bad_prediction_after: Option<usize>,
    nonconverged: bool,
    nonfinite_fit: bool,
    fit_moments: bool,
}
impl FitBackend for Mock {
    type Model = ();
    fn fit(
        &mut self,
        stage: AttemptStage,
        c: &Configuration,
        t: &TrainingPartition,
        b: &TransformBinding,
        _budget: &mut AttemptBudget,
    ) -> Result<FitSuccess<()>, BackendFailure> {
        let mean = if self.fit_moments {
            Some(
                FrozenPreprocessor::fit(t.data(), t.manifest(), &[], b.clone(), 8)
                    .unwrap()
                    .snapshot()
                    .terms[0]
                    .mean
                    .unwrap(),
            )
        } else {
            None
        };
        self.calls.push(Call {
            stage,
            id: c.id(),
            bases: t
                .manifest()
                .iter()
                .map(|b| b.base_instance.clone())
                .collect(),
            mean,
        });
        if stage == AttemptStage::Refit && self.global_refit {
            return Err(BackendFailure::Global(Integrity::FrozenInference));
        }
        if self.all_fail
            || (stage == AttemptStage::Refit && self.refit_fail)
            || (stage == AttemptStage::Fold(1) && self.fail.as_ref() == Some(&c.id()))
        {
            return Err(BackendFailure::Unavailable(LocalFailure::new(
                LocalKind::Numerical,
                "injected finite-input optimizer failure",
            )));
        }
        Ok(FitSuccess {
            model: (),
            receipt: FitReceipt {
                binding: b.clone(),
                converged: !self.nonconverged,
                finite_optimizer_state: !self.nonfinite_fit,
                retained_interactions: 0,
                capacity: None,
                capacity_pairs: vec![],
            },
        })
    }
    fn raw_logits(&mut self, _: &(), d: &MaskedDataset) -> Result<Vec<f64>, Integrity> {
        Ok(vec![
            if self.bad_prediction
                || self
                    .bad_prediction_after
                    .is_some_and(|call| self.calls.len() >= call)
            {
                f64::NAN
            } else {
                0.0
            };
            d.rows().len()
        ])
    }
}
fn failed_grid(kind: ModelKind) -> Vec<CandidateLedger> {
    configurations(kind)
        .into_iter()
        .map(|configuration| CandidateLedger {
            configuration,
            folds: std::array::from_fn(|_| FoldRecord {
                status: FoldStatus::Failed(LocalFailure::new(LocalKind::Numerical, "not eligible")),
                retained_interactions: None,
                capacity: None,
                capacity_pairs: vec![],
                oof: None,
            }),
        })
        .collect()
}
// SOURCE: Private pure-selection summaries, not public OOF admission/runtime data.
fn complete(c: &mut CandidateLedger, loss: f64, counts: [usize; 4]) {
    for (fold, f) in c.folds.iter_mut().enumerate() {
        let bases = TRAINING
            .iter()
            .filter(|b| b.fold == fold as u8)
            .map(|b| BaseLoss {
                base_id: b.base_id.into(),
                edges: (b.n * (b.n - 1) / 2) as usize,
                mean_loss: loss,
            })
            .collect();
        *f = FoldRecord {
            status: FoldStatus::Success,
            retained_interactions: Some(counts[fold]),
            capacity: None,
            capacity_pairs: vec![],
            oof: Some(OofLedger {
                predictions: vec![],
                bases,
            }),
        };
    }
}
#[test]
fn g08_08_exact20_cells_60_bases_per_fold() {
    assert_eq!(TRAINING.len(), 240);
    let mut cells = BTreeMap::new();
    for p in TRAINING {
        assert_eq!(p.fold, p.index % 4);
        cells
            .entry((p.family, p.n))
            .or_insert_with(Vec::new)
            .push(p.index);
    }
    assert_eq!(cells.len(), 20);
    for indices in cells.values_mut() {
        indices.sort();
        assert_eq!(indices, &(0..12).collect::<Vec<_>>());
    }
    let (data, labels, manifest) = fixture(None);
    let view = TrainingView::new(DataStage::Training, &data, &labels, &manifest).unwrap();
    assert_eq!(data.rows().len(), 13740);
    for fold in 0..4 {
        let train = view.partition(Some(fold), false).unwrap();
        let held = view.partition(Some(fold), true).unwrap();
        assert_eq!(train.manifest().len(), 180);
        assert_eq!(held.manifest().len(), 60);
        assert_eq!(held.data().rows().len(), 3435);
        let a = train
            .manifest()
            .iter()
            .map(|b| b.base_instance.as_str())
            .collect::<BTreeSet<_>>();
        let b = held
            .manifest()
            .iter()
            .map(|b| b.base_instance.as_str())
            .collect::<BTreeSet<_>>();
        assert!(a.is_disjoint(&b));
        for (family, n) in cells.keys() {
            let held_count = TRAINING
                .iter()
                .filter(|p| p.family == *family && p.n == *n && p.fold == fold)
                .count();
            assert_eq!(held_count, 3);
        }
    }
    assert_eq!(view.partition(None, false).unwrap().manifest().len(), 240);
    assert!(matches!(
        view.partition(Some(4), false),
        Err(Integrity::Configuration)
    ));
    assert!(matches!(
        view.partition(None, true),
        Err(Integrity::Configuration)
    ));
    let mut duplicate = manifest.clone();
    duplicate[1] = duplicate[0].clone();
    assert!(matches!(
        TrainingView::new(DataStage::Training, &data, &labels, &duplicate),
        Err(Integrity::Population)
    ));
    let mut wrong_n = manifest.clone();
    wrong_n[0].vertices = 8;
    assert!(matches!(
        TrainingView::new(DataStage::Training, &data, &labels, &wrong_n),
        Err(Integrity::Population)
    ));
    let missing = MaskedDataset::new(
        data.features().to_vec(),
        data.rows()[1..].to_vec(),
        (1..data.rows().len())
            .flat_map(|i| data.row_values(i).unwrap().to_vec())
            .collect(),
    )
    .unwrap();
    assert!(matches!(
        TrainingView::new(DataStage::Training, &missing, &labels[1..], &manifest),
        Err(Integrity::PrimaryRows)
    ));
    let mut unknown = labels.clone();
    unknown[0] = EdgeLabel::Unknown;
    assert!(matches!(
        TrainingView::new(DataStage::Training, &data, &unknown, &manifest),
        Err(Integrity::UnknownLabels)
    ));
}
#[test]
fn g08_08_fold_local_preprocessing_no_siblings() {
    let (d, y, m) = fixture(None);
    let (changed, cy, cm) = fixture(Some(0));
    let a = TrainingView::new(DataStage::Training, &d, &y, &m).unwrap();
    let b = TrainingView::new(DataStage::Training, &changed, &cy, &cm).unwrap();
    let mut first = Mock {
        fit_moments: true,
        ..Mock::default()
    };
    let mut second = Mock {
        fit_moments: true,
        ..Mock::default()
    };
    assert!(matches!(
        run(&a, ModelKind::Nn, &bindings(), &mut first).terminal,
        Terminal::Fitted(())
    ));
    assert!(matches!(
        run(&b, ModelKind::Nn, &bindings(), &mut second).terminal,
        Terminal::Fitted(())
    ));
    assert_eq!(first.calls.len(), 17);
    assert_eq!(second.calls.len(), 17);
    for (one, two) in first.calls.iter().zip(&second.calls) {
        if one.stage == AttemptStage::Fold(0) {
            assert_eq!(one.mean, two.mean);
        } else {
            assert_ne!(one.mean, two.mean);
        }
        if let AttemptStage::Fold(fold) = one.stage {
            assert_eq!(one.bases.len(), 180);
            for id in &one.bases {
                assert_ne!(
                    TRAINING.iter().find(|p| p.base_id == id).unwrap().fold,
                    fold
                );
            }
        }
    }
    let mut siblings = d.rows().to_vec();
    siblings[0].instance.push_str("|sibling");
    let sibling = MaskedDataset::new(
        d.features().to_vec(),
        siblings,
        (0..d.rows().len())
            .flat_map(|i| d.row_values(i).unwrap().to_vec())
            .collect(),
    )
    .unwrap();
    assert!(matches!(
        TrainingView::new(DataStage::Training, &sibling, &y, &m),
        Err(Integrity::PrimaryRows)
    ));
    // SOURCE: Actual fresh variant/prepared-fit bridge on two tiny invented
    // complete primary tables, not the registered240 metadata/feature fixture.
    let features = variants::feature_columns();
    let mut rows = Vec::new();
    let mut values = Vec::new();
    let mut labels = Vec::new();
    let mut manifest = Vec::new();
    for id in ["toy|a", "toy|b"] {
        manifest.push(PrimaryBase {
            base_instance: id.into(),
            instance: id.into(),
            vertices: 3,
        });
        for (i, (u, v)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
            rows.push(EdgeRow {
                base_instance: id.into(),
                instance: id.into(),
                from: u,
                to: v,
            });
            labels.push(if i == 0 {
                EdgeLabel::No
            } else {
                EdgeLabel::All
            });
            values.extend((0..64).map(|col| Some(if col < 42 { i as f64 - 1.0 } else { 0.0 })));
        }
    }
    let data = MaskedDataset::new(features, rows, values).unwrap();
    let partition = TrainingPartition {
        data,
        labels,
        manifest,
    };
    let config = Configuration::new(
        ModelKind::Sre(Variant::Raw),
        Lambda::LOne,
        InteractionMode::Off,
    )
    .unwrap();
    let mut backend = PreparedSreBackend;
    let fitted = match backend.fit(
        AttemptStage::Fold(0),
        &config,
        &partition,
        &binding("cv0"),
        &mut AttemptBudget::registered(),
    ) {
        Ok(v) => v,
        Err(e) => panic!("tiny bridge failed: {e:?}"),
    };
    assert!(fitted.receipt.converged);
    assert_eq!(fitted.receipt.retained_interactions, 0);
    let before = fitted.model.model().preprocessing().snapshot();
    assert!(
        backend
            .raw_logits(&fitted.model, partition.data())
            .unwrap()
            .iter()
            .all(|z| z.is_finite())
    );
    assert_eq!(before, fitted.model.model().preprocessing().snapshot());
}
#[test]
#[allow(non_snake_case)]
fn g08_08_OOF_base_weight_not_edge_pool() {
    let mut rows = vec![OofPrediction {
        base_id: "a".into(),
        u: 0,
        v: 1,
        y: false,
        raw_logit: 1000.0,
    }];
    for (u, v) in [(0, 1), (0, 2), (1, 2)] {
        rows.push(OofPrediction {
            base_id: "b".into(),
            u,
            v,
            y: true,
            raw_logit: 0.0,
        });
    }
    let oof = oof_ledger(rows.clone()).unwrap();
    let average = oof.bases().iter().map(|b| b.mean_loss / 2.0).sum::<f64>();
    assert!((average - (1000.0 + 2.0_f64.ln()) / 2.0).abs() < 1e-10);
    assert!((average - (1000.0 + 3.0 * 2.0_f64.ln()) / 4.0).abs() > 200.0);
    assert_eq!(raw_logit_loss(1000.0, false).unwrap(), 1000.0);
    assert_eq!(raw_logit_loss(-1000.0, true).unwrap(), 1000.0);
    assert!(raw_logit_loss(40.0, true).unwrap() > 0.0);
    rows.reverse();
    assert_eq!(oof_ledger(rows.clone()).unwrap(), oof);
    rows[0].raw_logit = f64::NAN;
    assert_eq!(oof_ledger(rows), Err(Integrity::FrozenInference));
    for z in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(raw_logit_loss(z, true), Err(Integrity::FrozenInference));
    }
    let row = OofPrediction {
        base_id: "a".into(),
        u: 0,
        v: 1,
        y: true,
        raw_logit: 0.0,
    };
    assert_eq!(
        oof_ledger(vec![row.clone(), row]),
        Err(Integrity::FrozenInference)
    );
}
#[test]
fn g08_08_global_band_not_rolling() {
    let mut grid = failed_grid(ModelKind::Sre(Variant::Full));
    complete(&mut grid[0], 0.0, [5; 4]);
    complete(&mut grid[1], 8e-9, [2; 4]);
    complete(&mut grid[2], 16e-9, [0; 4]);
    let selected = select(&grid).unwrap().unwrap();
    assert_eq!(selected.global_min_loss, 0.0);
    assert_eq!(selected.selected, grid[1].configuration);
    assert_eq!(selected.eligible_band.len(), 2);
    assert!(!selected.eligible_band.contains(&grid[2].configuration.id()));
    let expected = selected.clone();
    grid.reverse();
    assert_eq!(select(&grid).unwrap().unwrap(), expected);
    grid[0].folds[0].status = FoldStatus::Success;
    grid[0].folds[0].oof = None;
    assert_eq!(select(&grid), Err(Integrity::Ledger));
}
#[test]
#[allow(non_snake_case)]
fn g08_08_canonical_ID_tokens_and_tie_count() {
    assert_eq!(
        Configuration::new(
            ModelKind::Sre(Variant::Full),
            Lambda::L01,
            InteractionMode::On
        )
        .unwrap()
        .id(),
        "FULL|lambda=0.01|interactions=on"
    );
    assert_eq!(
        [Lambda::L001, Lambda::L01, Lambda::L1, Lambda::LOne].map(Lambda::token),
        ["0.001", "0.01", "0.1", "1"]
    );
    assert!(
        Configuration::new(
            ModelKind::Sre(Variant::InteractionsOff),
            Lambda::LOne,
            InteractionMode::On
        )
        .is_err()
    );
    assert!(Configuration::new(ModelKind::Nn, Lambda::LOne, InteractionMode::On).is_err());
    assert_eq!(configurations(ModelKind::AlphaBaseline).len(), 4);
    let mut grid = failed_grid(ModelKind::Sre(Variant::Full));
    complete(&mut grid[0], 0.0, [4, 0, 0, 0]);
    complete(&mut grid[1], 0.0, [0, 0, 0, 3]);
    assert_eq!(
        select(&grid).unwrap().unwrap().selected,
        grid[1].configuration
    );
    for c in &mut grid {
        complete(c, 0.0, [0; 4]);
    }
    let chosen = select(&grid).unwrap().unwrap().selected;
    assert_eq!(chosen.lambda(), Lambda::LOne);
    assert_eq!(chosen.mode(), InteractionMode::Off);
    let mut missing = grid.clone();
    missing.pop();
    assert_eq!(select(&missing), Err(Integrity::Ledger));
    let mut duplicate = grid.clone();
    duplicate[1] = duplicate[0].clone();
    assert_eq!(select(&duplicate), Err(Integrity::Ledger));
    let mut bad = grid.clone();
    bad[0].folds[0].oof.as_mut().unwrap().bases[0].mean_loss = f64::NAN;
    assert_eq!(select(&bad), Err(Integrity::Ledger));
    let mut cross = grid.clone();
    cross[0].configuration =
        Configuration::new(ModelKind::Nn, Lambda::L001, InteractionMode::Off).unwrap();
    assert_eq!(select(&cross), Err(Integrity::Ledger));
    let capacity_config = Configuration::new(
        ModelKind::Sre(Variant::RawCapacity),
        Lambda::LOne,
        InteractionMode::Off,
    )
    .unwrap();
    let mut receipt = FitReceipt {
        binding: binding("cv0"),
        converged: true,
        finite_optimizer_state: true,
        retained_interactions: 1,
        capacity: Some(CapacityAudit {
            full_retained_target: 43,
            starting_retained: 42,
            additional_pairs_examined: 1,
            additional_pairs_retained: 1,
        }),
        capacity_pairs: vec![CapacityPair {
            left: "cost".into(),
            right: "cost".into(),
            disposition: DropReason::Retained,
        }],
    };
    assert!(check_receipt(&capacity_config, &binding("cv0"), &receipt).is_ok());
    receipt.capacity_pairs.clear();
    assert!(matches!(
        check_receipt(&capacity_config, &binding("cv0"), &receipt),
        Err(BackendFailure::Global(Integrity::Ledger))
    ));
}
#[test]
fn g08_08_any_fold_failure_excludes_whole_config() {
    let (d, y, m) = fixture(None);
    let view = TrainingView::new(DataStage::Training, &d, &y, &m).unwrap();
    let config = configurations(ModelKind::Sre(Variant::Full))[0].id();
    let mut backend = Mock {
        fail: Some(config.clone()),
        ..Mock::default()
    };
    let outcome = run(
        &view,
        ModelKind::Sre(Variant::Full),
        &bindings(),
        &mut backend,
    );
    assert!(matches!(outcome.terminal, Terminal::Fitted(())));
    let failed = outcome
        .ledger
        .candidates
        .iter()
        .find(|c| c.configuration.id() == config)
        .unwrap();
    assert_eq!(failed.folds[0].status, FoldStatus::Success);
    assert!(matches!(failed.folds[1].status, FoldStatus::Failed(_)));
    assert_eq!(
        failed.folds[2].status,
        FoldStatus::NotAttempted(NotAttempted::PriorFoldFailed)
    );
    assert_eq!(
        failed.folds[3].status,
        FoldStatus::NotAttempted(NotAttempted::PriorFoldFailed)
    );
    assert!(
        outcome
            .ledger
            .selection
            .as_ref()
            .unwrap()
            .scores
            .iter()
            .find(|c| c.configuration.id() == config)
            .unwrap()
            .loss
            .is_none()
    );
    let recovered = select(&outcome.ledger.candidates).unwrap().unwrap();
    assert_ne!(recovered.selected.id(), config);
    assert_eq!(Some(recovered), outcome.ledger.selection);
    assert_eq!(backend.calls.len(), 31);
    for (nonconverged, nonfinite_fit) in [(true, false), (false, true)] {
        let mut b = Mock {
            nonconverged,
            nonfinite_fit,
            ..Mock::default()
        };
        assert!(matches!(
            run(&view, ModelKind::Nn, &bindings(), &mut b).terminal,
            Terminal::NoEligible
        ));
        assert_eq!(b.calls.len(), 4);
    }
    let mut corrupted = Mock {
        bad_prediction: true,
        ..Mock::default()
    };
    let stopped = run(&view, ModelKind::Nn, &bindings(), &mut corrupted);
    assert!(matches!(
        stopped.terminal,
        Terminal::GlobalStop(Integrity::FrozenInference)
    ));
    assert_eq!(corrupted.calls.len(), 1);
    assert!(matches!(
        stopped.ledger.candidates[0].folds[1].status,
        FoldStatus::NotAttempted(NotAttempted::GlobalStop)
    ));
    // SOURCE: Authentic run outcomes with an eligible prefix, not a fabricated
    // selector-only ledger. Every OOF value is invented by the mock backend.
    for completed in 1..=3 {
        let mut corrupted = Mock {
            bad_prediction_after: Some(4 * completed + 1),
            ..Mock::default()
        };
        let stopped = run(&view, ModelKind::Nn, &bindings(), &mut corrupted);
        assert!(matches!(
            stopped.terminal,
            Terminal::GlobalStop(Integrity::FrozenInference)
        ));
        assert!(stopped.ledger.selection.is_none());
        assert_eq!(stopped.ledger.refit, RefitStatus::NotAttempted);
        assert_eq!(corrupted.calls.len(), 4 * completed + 1);
        assert!(
            corrupted
                .calls
                .iter()
                .all(|c| c.stage != AttemptStage::Refit)
        );
        assert!(stopped.ledger.candidates[..completed].iter().all(|c| {
            c.folds.iter().all(|f| {
                f.status == FoldStatus::Success
                    && f.oof.as_ref().is_some_and(|oof| {
                        oof.bases().len() == 60 && oof.predictions().len() == 3435
                    })
            })
        }));
        let failed = &stopped.ledger.candidates[completed];
        assert_eq!(
            failed.folds[0].status,
            FoldStatus::Stopped(Integrity::FrozenInference)
        );
        assert!(failed.folds[0].oof.is_none());
        assert!(failed.folds[1..].iter().all(|f| {
            f.status == FoldStatus::NotAttempted(NotAttempted::GlobalStop) && f.oof.is_none()
        }));
        assert!(stopped.ledger.candidates[completed + 1..].iter().all(|c| {
            c.folds.iter().all(|f| {
                f.status == FoldStatus::NotAttempted(NotAttempted::GlobalStop) && f.oof.is_none()
            })
        }));
        // J63-R01: use exactly the unchanged public candidate vector returned
        // above; an earlier eligible winner must never escape the global stop.
        assert_eq!(
            select(&stopped.ledger.candidates),
            Err(Integrity::FrozenInference)
        );
    }
    for error in [
        Integrity::FrozenInference,
        Integrity::Binding,
        Integrity::Backend(ModelError::InvalidData("injected invalid data".into())),
    ] {
        for completed in 1..=3 {
            let mut candidates = failed_grid(ModelKind::Nn);
            for c in candidates.iter_mut().take(completed) {
                complete(c, 0.25, [0; 4]);
            }
            candidates[completed].folds[0].status = FoldStatus::Stopped(error.clone());
            assert_eq!(select(&candidates), Err(error.clone()));
        }
        // Preserve a specific cause even after an earlier generic global
        // marker, and before an invalid successful-prefix loss is reduced.
        let mut candidates = failed_grid(ModelKind::Nn);
        complete(&mut candidates[0], f64::NAN, [0; 4]);
        candidates[1].folds[0].status = FoldStatus::NotAttempted(NotAttempted::GlobalStop);
        candidates[2].folds[0].status = FoldStatus::Stopped(error.clone());
        assert_eq!(select(&candidates), Err(error));
    }
    let mut marker_only = failed_grid(ModelKind::Nn);
    complete(&mut marker_only[0], 0.25, [0; 4]);
    marker_only[1].folds[0].status = FoldStatus::NotAttempted(NotAttempted::GlobalStop);
    assert_eq!(select(&marker_only), Err(Integrity::Ledger));
}
#[test]
fn g08_08_no_eligible_and_failed_refit_no_runnerup() {
    let (d, y, m) = fixture(None);
    let view = TrainingView::new(DataStage::Training, &d, &y, &m).unwrap();
    let mut b = Mock {
        all_fail: true,
        ..Mock::default()
    };
    let out = run(&view, ModelKind::Nn, &bindings(), &mut b);
    assert!(matches!(out.terminal, Terminal::NoEligible));
    assert!(out.ledger.selection.is_none());
    assert_eq!(out.ledger.refit, RefitStatus::NoEligible);
    assert_eq!(b.calls.len(), 4);
    assert!(b.calls.iter().all(|c| c.stage != AttemptStage::Refit));
    let mut b = Mock {
        refit_fail: true,
        ..Mock::default()
    };
    let out = run(&view, ModelKind::Nn, &bindings(), &mut b);
    assert!(matches!(out.terminal, Terminal::RefitFailed));
    let selected = out.ledger.selection.unwrap().selected;
    assert_eq!(selected.lambda(), Lambda::LOne);
    assert_eq!(
        b.calls
            .iter()
            .filter(|c| c.stage == AttemptStage::Refit)
            .count(),
        1
    );
    assert_eq!(b.calls.last().unwrap().id, selected.id());
    assert_eq!(b.calls.last().unwrap().bases.len(), 240);
    assert_eq!(b.calls.len(), 17);
    let mut b = Mock {
        global_refit: true,
        ..Mock::default()
    };
    assert!(matches!(
        run(&view, ModelKind::Nn, &bindings(), &mut b).terminal,
        Terminal::GlobalStop(Integrity::FrozenInference)
    ));
    assert_eq!(
        b.calls
            .iter()
            .filter(|c| c.stage == AttemptStage::Refit)
            .count(),
        1
    );
}
#[test]
fn g08_08_calibration_final_views_rejected() {
    let (d, y, m) = fixture(None);
    for stage in [
        DataStage::Calibration,
        DataStage::SolverValidation,
        DataStage::Final,
    ] {
        assert!(matches!(
            TrainingView::new(stage, &d, &[], &[]),
            Err(Integrity::WrongStage)
        ));
    }
    assert!(TrainingView::new(DataStage::Training, &d, &y, &m).is_ok());
    let mut fold = std::array::from_fn(|i| binding(&format!("cv{i}")));
    fold[0].fold = "calibration".into();
    assert!(matches!(
        CvBindings::new(fold, binding("refit")),
        Err(Integrity::Binding)
    ));
    let mut fold = std::array::from_fn(|i| binding(&format!("cv{i}")));
    fold[0].source_sha256 = "e".repeat(64);
    assert!(matches!(
        CvBindings::new(fold, binding("refit")),
        Err(Integrity::Binding)
    ));
    let mut fold = std::array::from_fn(|i| binding(&format!("cv{i}")));
    fold[0].manifest_sha256 = "invalid".into();
    assert!(matches!(
        CvBindings::new(fold, binding("refit")),
        Err(Integrity::Binding)
    ));
}
