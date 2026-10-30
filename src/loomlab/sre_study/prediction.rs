//! PROPOSED: M-R1 prediction adapters; no data, teacher or study authorization.
//! Immutable model/calibration states do not authenticate caller source receipts.
//! G10 still owns hard process limits, custody, complete populations and cleanup.
use super::{cv, features, raw, registry, variants};
use crate::loomlab::sre_constrained_fit as constrained;
use crate::loomlab::sre_model::preprocess::{
    DropReason, FeatureKind, MaskedDataset, PreprocessingSnapshot, PrimaryBase, TermExpression,
    TransformBinding,
};
use crate::loomlab::sre_model::{EdgeLabel, EdgeRow};
use crate::loomlab::sre_study_identity::{self as identity, CanonicalSha256, Digest};
use crate::loomlab::tsp::{catalog, exact, restricted_mask as restricted};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION: &str = "sre-study-m-r1-prediction-v1";
pub const LOSS_EPSILON: f64 = 1e-12;
pub const CANDIDATE_K: [usize; 3] = [2, 4, 8];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Input(&'static str),
    Cv(cv::Integrity),
    Constrained(constrained::IntegrityError),
    Identity,
    AlphaUnavailable,
}
impl From<cv::Integrity> for Error {
    fn from(e: cv::Integrity) -> Self {
        Self::Cv(e)
    }
}
impl From<constrained::IntegrityError> for Error {
    fn from(e: constrained::IntegrityError) -> Self {
        Self::Constrained(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactKind {
    Model,
    Preprocessor,
    Calibrator,
    RawScores,
    CalibratedScores,
    Candidates,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtifactIdentity {
    pub kind: ArtifactKind,
    pub sha256: Digest,
}
fn artifact(kind: ArtifactKind, parts: &[&[u8]]) -> Result<ArtifactIdentity, Error> {
    let mut h = CanonicalSha256::new();
    for part in std::iter::once(VERSION.as_bytes())
        .chain(std::iter::once(match kind {
            ArtifactKind::Model => b"model".as_slice(),
            ArtifactKind::Preprocessor => b"preprocessor",
            ArtifactKind::Calibrator => b"calibrator",
            ArtifactKind::RawScores => b"raw-scores",
            ArtifactKind::CalibratedScores => b"calibrated-scores",
            ArtifactKind::Candidates => b"candidates",
        }))
        .chain(parts.iter().copied())
    {
        h.update(&(part.len() as u64).to_le_bytes())
            .map_err(|_| Error::Identity)?;
        h.update(part).map_err(|_| Error::Identity)?;
    }
    Ok(ArtifactIdentity {
        kind,
        sha256: h.finish(),
    })
}
fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let e = z.exp();
        e / (1.0 + e)
    }
}
fn finite(z: f64) -> Result<f64, Error> {
    if z.is_finite() {
        Ok(z)
    } else {
        Err(Error::Input("nonfinite frozen value"))
    }
}
fn scalar_index(kind: cv::ModelKind) -> Result<usize, cv::Integrity> {
    match kind {
        cv::ModelKind::Nn => Ok(1),
        cv::ModelKind::AlphaBaseline => Ok(57),
        _ => Err(cv::Integrity::UnsupportedBackend),
    }
}
fn scalar(
    data: &MaskedDataset,
    row: usize,
    kind: cv::ModelKind,
) -> Result<Option<f64>, cv::Integrity> {
    let index = scalar_index(kind)?;
    let v = data.row_values(row).ok_or(cv::Integrity::PrimaryRows)?[index];
    if v.is_some_and(|x| !x.is_finite()) {
        return Err(cv::Integrity::FrozenInference);
    }
    Ok(v)
}
fn registry_data(data: &MaskedDataset) -> Result<(), cv::Integrity> {
    if data.features() == variants::feature_columns() {
        Ok(())
    } else {
        Err(cv::Integrity::Binding)
    }
}

/// PROPOSED: Production backends use the same registered controller, not a new CV.
pub struct PredictionBackend {
    admission: Result<bool, cv::Integrity>,
}
impl PredictionBackend {
    fn inference() -> Self {
        Self {
            admission: Ok(false),
        }
    }
    fn training(view: &cv::TrainingView<'_>, kind: cv::ModelKind) -> Self {
        // SOURCE: Census every baseline scalar before any fold, without labels.
        // Expected optional missingness never reduces the complete240 population.
        let admission = if matches!(kind, cv::ModelKind::Sre(_)) {
            Ok(false)
        } else {
            view.partition(None, false).and_then(|all| {
                registry_data(all.data())?;
                let mut missing = false;
                for i in 0..all.data().rows().len() {
                    missing |= scalar(all.data(), i, kind)?.is_none();
                }
                Ok(missing)
            })
        };
        Self { admission }
    }
}
pub enum FittedModel {
    Sre(cv::PreparedSreModel),
    Monotone {
        kind: cv::ModelKind,
        model: constrained::MonotoneModel,
    },
}
impl cv::FitBackend for PredictionBackend {
    type Model = FittedModel;
    fn fit(
        &mut self,
        stage: cv::AttemptStage,
        c: &cv::Configuration,
        t: &cv::TrainingPartition,
        binding: &TransformBinding,
        budget: &mut cv::AttemptBudget,
    ) -> Result<cv::FitSuccess<FittedModel>, cv::BackendFailure> {
        match &self.admission {
            Err(e) => return Err(cv::BackendFailure::Global(e.clone())),
            Ok(true) => {
                return Err(cv::BackendFailure::Unavailable(cv::LocalFailure::new(
                    cv::LocalKind::TrainingUnavailable,
                    "complete240 baseline scalar census unavailable",
                )));
            }
            Ok(false) => {}
        }
        if matches!(c.kind(), cv::ModelKind::Sre(_)) {
            let f = cv::FitBackend::fit(&mut cv::PreparedSreBackend, stage, c, t, binding, budget)?;
            return Ok(cv::FitSuccess {
                model: FittedModel::Sre(f.model),
                receipt: f.receipt,
            });
        }
        let mut rows = Vec::new();
        registry_data(t.data()).map_err(cv::BackendFailure::Global)?;
        for (i, r) in t.data().rows().iter().enumerate() {
            let x = scalar(t.data(), i, c.kind())
                .map_err(cv::BackendFailure::Global)?
                .ok_or_else(|| {
                    cv::BackendFailure::Unavailable(cv::LocalFailure::new(
                        cv::LocalKind::TrainingUnavailable,
                        "complete baseline scalar unavailable",
                    ))
                })?;
            rows.push(constrained::ScalarRow {
                base_id: r.base_instance.clone(),
                u: r.from,
                v: r.to,
                x,
                y: t.labels()[i] != EdgeLabel::No,
            });
        }
        let data = constrained::ScalarData::new(constrained::InputKind::BaselineScalar, rows)
            .map_err(|_| cv::BackendFailure::Global(cv::Integrity::PrimaryRows))?;
        // SOURCE: The enclosing attempt begins before partition/scalar allocation.
        // A new constrained monitor never resets that enclosing deadline.
        let mut observer = |_| {
            if budget.expired() {
                constrained::FitSignal::ControlledResourceRefusal
            } else {
                constrained::FitSignal::Continue
            }
        };
        let attempt = constrained::fit_monotone_with_monitor(
            &data,
            c.lambda().numeric(),
            &mut constrained::FitMonitor::with_observer(&mut observer),
        );
        let model = match attempt {
            Ok(m) => m,
            Err(constrained::FitError::Stop(e)) => {
                return Err(cv::BackendFailure::Global(cv::Integrity::Backend(
                    crate::loomlab::sre_model::ModelError::InvalidData(format!(
                        "constrained fit integrity: {e:?}"
                    )),
                )));
            }
            Err(constrained::FitError::Unavailable(f)) => {
                let kind = match f.reason {
                    constrained::FailureReason::Numerical(_) => cv::LocalKind::Numerical,
                    constrained::FailureReason::IterationLimit => cv::LocalKind::IterationLimit,
                    constrained::FailureReason::WallLimit => cv::LocalKind::WallLimit,
                    constrained::FailureReason::ResourceRefusal if budget.expired() => {
                        cv::LocalKind::WallLimit
                    }
                    constrained::FailureReason::ResourceRefusal => {
                        cv::LocalKind::ControlledResource
                    }
                };
                return Err(cv::BackendFailure::Unavailable(cv::LocalFailure::new(
                    kind,
                    &format!("{f:?}"),
                )));
            }
        };
        Ok(cv::FitSuccess {
            model: FittedModel::Monotone {
                kind: c.kind(),
                model,
            },
            receipt: cv::FitReceipt {
                binding: binding.clone(),
                converged: true,
                finite_optimizer_state: true,
                retained_interactions: 0,
                capacity: None,
                capacity_pairs: vec![],
            },
        })
    }
    fn raw_logits(
        &mut self,
        model: &FittedModel,
        data: &MaskedDataset,
    ) -> Result<Vec<f64>, cv::Integrity> {
        match model {
            FittedModel::Sre(m) => cv::FitBackend::raw_logits(&mut cv::PreparedSreBackend, m, data),
            FittedModel::Monotone { kind, model } => {
                registry_data(data)?;
                (0..data.rows().len())
                    .map(|i| {
                        let x = scalar(data, i, *kind)?.ok_or(cv::Integrity::FrozenInference)?;
                        model.logit(x).map_err(|_| cv::Integrity::FrozenInference)
                    })
                    .collect()
            }
        }
    }
}

fn baseline_available(model: &FittedModel, data: &MaskedDataset) -> Result<(), Error> {
    if let FittedModel::Monotone { kind, .. } = model {
        registry_data(data)?;
        for i in 0..data.rows().len() {
            if scalar(data, i, *kind)?.is_none() {
                return Err(Error::AlphaUnavailable);
            }
        }
    }
    Ok(())
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-|".contains(&b))
}
fn preprocessing_text(s: &PreprocessingSnapshot) -> String {
    let b = &s.binding;
    let mut text = format!(
        "preprocessing-v{}\n{}\t{}\t{}\t{}\t{}\t{}\n{}\t{}\n",
        s.version,
        b.protocol,
        b.protocol_sha256,
        b.registry_sha256,
        b.manifest_sha256,
        b.source_sha256,
        b.fold,
        s.training_rows,
        s.training_bases
    );
    for f in &s.features {
        let kind = match f.kind {
            FeatureKind::Required => 0,
            FeatureKind::Optional => 1,
            FeatureKind::MissingIndicator => 2,
        };
        text.push_str(&format!("{}\t{}\t{kind}\n", f.name, f.group));
    }
    for t in &s.terms {
        let expression = match t.expression {
            TermExpression::Main(i) => format!("main:{i}"),
            TermExpression::Product(a, b) => format!("product:{a}:{b}"),
        };
        let disposition = match t.disposition {
            DropReason::Retained => 0,
            DropReason::AllMissing => 1,
            DropReason::Constant => 2,
            DropReason::ParentDropped => 3,
        };
        let bits = |x: Option<f64>| {
            x.map(|z| format!("{:016x}", z.to_bits()))
                .unwrap_or_else(|| "-".into())
        };
        text.push_str(&format!(
            "{}\t{expression}\t{disposition}\t{}\t{}\t{}\t{}\n",
            t.name,
            bits(t.mean),
            bits(t.scale),
            t.observed_bases,
            t.observed_rows
        ));
    }
    text
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelIdentities {
    pub model: ArtifactIdentity,
    pub preprocessor: ArtifactIdentity,
    pub source_sha256: String,
    pub feature_schema_sha256: Digest,
}
fn model_identities(
    model: &FittedModel,
    selected: &str,
    binding: &TransformBinding,
) -> Result<ModelIdentities, Error> {
    let (body, preprocessing) = match model {
        FittedModel::Sre(m) => (
            m.model().to_text(),
            preprocessing_text(&m.model().preprocessing().snapshot()),
        ),
        FittedModel::Monotone { kind, model } => {
            let p = model.parameters();
            (
                format!(
                    "{}\n{}\n{:016x}\t{:016x}\n",
                    constrained::ALGORITHM_VERSION,
                    kind.id(),
                    p.slope.to_bits(),
                    p.intercept.to_bits()
                ),
                format!(
                    "baseline-scalar-v1\n{}\n{}\nno-standardization\n",
                    kind.id(),
                    registry::COLUMNS[scalar_index(*kind)?].id
                ),
            )
        }
    };
    let schema = features::schema_digest().map_err(|_| Error::Identity)?;
    let binding_text = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\n",
        binding.protocol,
        binding.protocol_sha256,
        binding.registry_sha256,
        binding.manifest_sha256,
        binding.source_sha256,
        binding.fold
    );
    let preprocessor = artifact(
        ArtifactKind::Preprocessor,
        &[preprocessing.as_bytes(), binding_text.as_bytes()],
    )?;
    let model = artifact(
        ArtifactKind::Model,
        &[
            selected.as_bytes(),
            body.as_bytes(),
            &preprocessor.sha256,
            &schema,
            binding_text.as_bytes(),
        ],
    )?;
    Ok(ModelIdentities {
        model,
        preprocessor,
        source_sha256: binding.source_sha256.clone(),
        feature_schema_sha256: schema,
    })
}

pub struct Trained {
    model: FittedModel,
    kind: cv::ModelKind,
    identities: ModelIdentities,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnavailableReason {
    NoEligibleConfiguration,
    SelectedRefitFailed,
}
pub enum TrainingTerminal {
    Trained(Trained),
    Unavailable(UnavailableReason),
    Stop(Error),
}
pub struct TrainingResult {
    pub ledger: cv::RunLedger,
    pub terminal: TrainingTerminal,
}
pub fn train(
    view: &cv::TrainingView<'_>,
    kind: cv::ModelKind,
    bindings: &cv::CvBindings,
) -> TrainingResult {
    let out = cv::run(
        view,
        kind,
        bindings,
        &mut PredictionBackend::training(view, kind),
    );
    let terminal = match out.terminal {
        cv::Terminal::Fitted(model) => {
            let receipt = match &out.ledger.refit {
                cv::RefitStatus::Success(r) => Some(r),
                _ => None,
            };
            match (receipt, &out.ledger.selection) {
                (Some(r), Some(s)) => {
                    match model_identities(&model, &s.selected.id(), &r.binding) {
                        Ok(identities) => TrainingTerminal::Trained(Trained {
                            model,
                            kind,
                            identities,
                        }),
                        Err(e) => TrainingTerminal::Stop(e),
                    }
                }
                _ => TrainingTerminal::Stop(Error::Input("missing refit receipt")),
            }
        }
        cv::Terminal::NoEligible => {
            TrainingTerminal::Unavailable(UnavailableReason::NoEligibleConfiguration)
        }
        cv::Terminal::RefitFailed => {
            TrainingTerminal::Unavailable(UnavailableReason::SelectedRefitFailed)
        }
        cv::Terminal::GlobalStop(e) => TrainingTerminal::Stop(Error::Cv(e)),
    };
    TrainingResult {
        ledger: out.ledger,
        terminal,
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MissingPrediction {
    pub reason: UnavailableReason,
    pub raw_series: Option<Vec<PredictionRow>>,
    pub calibrated_series: Option<Vec<PredictionRow>>,
    pub deployment_fallback_id: &'static str,
    pub learned_success: bool,
}
pub fn missing_prediction(reason: UnavailableReason) -> MissingPrediction {
    MissingPrediction {
        reason,
        raw_series: None,
        calibrated_series: None,
        deployment_fallback_id: "NN",
        learned_success: false,
    }
}

// SOURCE: Literal calibration identities/sizes are emitted from bound POPULATION.
pub const CALIBRATION: [(&str, u32); 80] = [
    ("SRE-EVAL-0035-v1|calibration|F1|6|0000", 6),
    ("SRE-EVAL-0035-v1|calibration|F1|6|0001", 6),
    ("SRE-EVAL-0035-v1|calibration|F1|6|0002", 6),
    ("SRE-EVAL-0035-v1|calibration|F1|6|0003", 6),
    ("SRE-EVAL-0035-v1|calibration|F1|8|0000", 8),
    ("SRE-EVAL-0035-v1|calibration|F1|8|0001", 8),
    ("SRE-EVAL-0035-v1|calibration|F1|8|0002", 8),
    ("SRE-EVAL-0035-v1|calibration|F1|8|0003", 8),
    ("SRE-EVAL-0035-v1|calibration|F1|12|0000", 12),
    ("SRE-EVAL-0035-v1|calibration|F1|12|0001", 12),
    ("SRE-EVAL-0035-v1|calibration|F1|12|0002", 12),
    ("SRE-EVAL-0035-v1|calibration|F1|12|0003", 12),
    ("SRE-EVAL-0035-v1|calibration|F1|16|0000", 16),
    ("SRE-EVAL-0035-v1|calibration|F1|16|0001", 16),
    ("SRE-EVAL-0035-v1|calibration|F1|16|0002", 16),
    ("SRE-EVAL-0035-v1|calibration|F1|16|0003", 16),
    ("SRE-EVAL-0035-v1|calibration|F2|6|0000", 6),
    ("SRE-EVAL-0035-v1|calibration|F2|6|0001", 6),
    ("SRE-EVAL-0035-v1|calibration|F2|6|0002", 6),
    ("SRE-EVAL-0035-v1|calibration|F2|6|0003", 6),
    ("SRE-EVAL-0035-v1|calibration|F2|8|0000", 8),
    ("SRE-EVAL-0035-v1|calibration|F2|8|0001", 8),
    ("SRE-EVAL-0035-v1|calibration|F2|8|0002", 8),
    ("SRE-EVAL-0035-v1|calibration|F2|8|0003", 8),
    ("SRE-EVAL-0035-v1|calibration|F2|12|0000", 12),
    ("SRE-EVAL-0035-v1|calibration|F2|12|0001", 12),
    ("SRE-EVAL-0035-v1|calibration|F2|12|0002", 12),
    ("SRE-EVAL-0035-v1|calibration|F2|12|0003", 12),
    ("SRE-EVAL-0035-v1|calibration|F2|16|0000", 16),
    ("SRE-EVAL-0035-v1|calibration|F2|16|0001", 16),
    ("SRE-EVAL-0035-v1|calibration|F2|16|0002", 16),
    ("SRE-EVAL-0035-v1|calibration|F2|16|0003", 16),
    ("SRE-EVAL-0035-v1|calibration|F3|6|0000", 6),
    ("SRE-EVAL-0035-v1|calibration|F3|6|0001", 6),
    ("SRE-EVAL-0035-v1|calibration|F3|6|0002", 6),
    ("SRE-EVAL-0035-v1|calibration|F3|6|0003", 6),
    ("SRE-EVAL-0035-v1|calibration|F3|8|0000", 8),
    ("SRE-EVAL-0035-v1|calibration|F3|8|0001", 8),
    ("SRE-EVAL-0035-v1|calibration|F3|8|0002", 8),
    ("SRE-EVAL-0035-v1|calibration|F3|8|0003", 8),
    ("SRE-EVAL-0035-v1|calibration|F3|12|0000", 12),
    ("SRE-EVAL-0035-v1|calibration|F3|12|0001", 12),
    ("SRE-EVAL-0035-v1|calibration|F3|12|0002", 12),
    ("SRE-EVAL-0035-v1|calibration|F3|12|0003", 12),
    ("SRE-EVAL-0035-v1|calibration|F3|16|0000", 16),
    ("SRE-EVAL-0035-v1|calibration|F3|16|0001", 16),
    ("SRE-EVAL-0035-v1|calibration|F3|16|0002", 16),
    ("SRE-EVAL-0035-v1|calibration|F3|16|0003", 16),
    ("SRE-EVAL-0035-v1|calibration|F4|6|0000", 6),
    ("SRE-EVAL-0035-v1|calibration|F4|6|0001", 6),
    ("SRE-EVAL-0035-v1|calibration|F4|6|0002", 6),
    ("SRE-EVAL-0035-v1|calibration|F4|6|0003", 6),
    ("SRE-EVAL-0035-v1|calibration|F4|8|0000", 8),
    ("SRE-EVAL-0035-v1|calibration|F4|8|0001", 8),
    ("SRE-EVAL-0035-v1|calibration|F4|8|0002", 8),
    ("SRE-EVAL-0035-v1|calibration|F4|8|0003", 8),
    ("SRE-EVAL-0035-v1|calibration|F4|12|0000", 12),
    ("SRE-EVAL-0035-v1|calibration|F4|12|0001", 12),
    ("SRE-EVAL-0035-v1|calibration|F4|12|0002", 12),
    ("SRE-EVAL-0035-v1|calibration|F4|12|0003", 12),
    ("SRE-EVAL-0035-v1|calibration|F4|16|0000", 16),
    ("SRE-EVAL-0035-v1|calibration|F4|16|0001", 16),
    ("SRE-EVAL-0035-v1|calibration|F4|16|0002", 16),
    ("SRE-EVAL-0035-v1|calibration|F4|16|0003", 16),
    ("SRE-EVAL-0035-v1|calibration|F5|6|0000", 6),
    ("SRE-EVAL-0035-v1|calibration|F5|6|0001", 6),
    ("SRE-EVAL-0035-v1|calibration|F5|6|0002", 6),
    ("SRE-EVAL-0035-v1|calibration|F5|6|0003", 6),
    ("SRE-EVAL-0035-v1|calibration|F5|8|0000", 8),
    ("SRE-EVAL-0035-v1|calibration|F5|8|0001", 8),
    ("SRE-EVAL-0035-v1|calibration|F5|8|0002", 8),
    ("SRE-EVAL-0035-v1|calibration|F5|8|0003", 8),
    ("SRE-EVAL-0035-v1|calibration|F5|12|0000", 12),
    ("SRE-EVAL-0035-v1|calibration|F5|12|0001", 12),
    ("SRE-EVAL-0035-v1|calibration|F5|12|0002", 12),
    ("SRE-EVAL-0035-v1|calibration|F5|12|0003", 12),
    ("SRE-EVAL-0035-v1|calibration|F5|16|0000", 16),
    ("SRE-EVAL-0035-v1|calibration|F5|16|0001", 16),
    ("SRE-EVAL-0035-v1|calibration|F5|16|0002", 16),
    ("SRE-EVAL-0035-v1|calibration|F5|16|0003", 16),
];

pub struct CalibrationView<'a> {
    data: &'a MaskedDataset,
    labels: &'a [EdgeLabel],
}
impl<'a> CalibrationView<'a> {
    pub fn new(
        stage: cv::DataStage,
        data: &'a MaskedDataset,
        labels: &'a [EdgeLabel],
        manifest: &[PrimaryBase],
    ) -> Result<Self, Error> {
        if stage != cv::DataStage::Calibration {
            return Err(Error::Input("calibration stage"));
        }
        validate_primary(data, manifest)?;
        if labels.len() != data.rows().len() || labels.contains(&EdgeLabel::Unknown) {
            return Err(Error::Input("complete calibration labels"));
        }
        if manifest.len() != CALIBRATION.len()
            || manifest.iter().any(|b| {
                !CALIBRATION
                    .iter()
                    .any(|&(id, n)| b.base_instance == id && b.vertices == n)
            })
        {
            return Err(Error::Input("complete exact80 calibration population"));
        }
        Ok(Self { data, labels })
    }
}
fn validate_primary(data: &MaskedDataset, manifest: &[PrimaryBase]) -> Result<(), Error> {
    if data.features() != variants::feature_columns() || manifest.is_empty() {
        return Err(Error::Input("registry/primary manifest"));
    }
    let mut bases = BTreeMap::new();
    let mut instances = BTreeSet::new();
    for b in manifest {
        if !raw::STUDY_SIZES.contains(&(b.vertices as usize))
            || bases.insert(b.base_instance.as_str(), b).is_some()
            || !instances.insert(b.instance.as_str())
        {
            return Err(Error::Input("duplicate or invalid primary"));
        }
    }
    let mut seen = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for r in data.rows() {
        let b = bases
            .get(r.base_instance.as_str())
            .ok_or(Error::Input("unplanned primary row"))?;
        if r.instance != b.instance
            || r.from >= r.to
            || r.to >= b.vertices
            || !seen.insert((r.base_instance.as_str(), r.from, r.to))
        {
            return Err(Error::Input("primary edge identity"));
        }
        *counts.entry(r.base_instance.as_str()).or_insert(0usize) += 1;
    }
    for b in manifest {
        let n = b.vertices as usize;
        if counts.get(b.base_instance.as_str()) != Some(&(n * (n - 1) / 2)) {
            return Err(Error::Input("incomplete primary rows"));
        }
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq)]
pub struct PredictionRow {
    pub edge: EdgeRow,
    pub z_raw: f64,
    pub z_cal: f64,
    pub p_raw: f64,
    pub p_cal: f64,
}
pub struct PredictionBatch {
    kind: cv::ModelKind,
    identities: ModelIdentities,
    calibrator: ArtifactIdentity,
    calibration_status: constrained::CalibrationStatus,
    raw_identity: ArtifactIdentity,
    calibrated_identity: ArtifactIdentity,
    cost_identities: BTreeMap<String, Digest>,
    rows: Vec<PredictionRow>,
}
impl PredictionBatch {
    pub fn rows(&self) -> &[PredictionRow] {
        &self.rows
    }
    pub fn kind(&self) -> cv::ModelKind {
        self.kind
    }
    pub fn model_identities(&self) -> &ModelIdentities {
        &self.identities
    }
    pub fn calibrator_identity(&self) -> ArtifactIdentity {
        self.calibrator
    }
    pub fn raw_identity(&self) -> ArtifactIdentity {
        self.raw_identity
    }
    pub fn calibrated_identity(&self) -> ArtifactIdentity {
        self.calibrated_identity
    }
    pub fn calibration_status(&self) -> constrained::CalibrationStatus {
        self.calibration_status
    }
}
fn batch(
    kind: cv::ModelKind,
    ids: &ModelIdentities,
    calibrator: ArtifactIdentity,
    calibration: &constrained::Calibration,
    data: &MaskedDataset,
    logits: Vec<f64>,
    cost_identities: BTreeMap<String, Digest>,
) -> Result<PredictionBatch, Error> {
    if logits.len() != data.rows().len() {
        return Err(Error::Input("logit cardinality"));
    }
    let mut rows = Vec::new();
    for (edge, z_raw) in data.rows().iter().cloned().zip(logits) {
        finite(z_raw)?;
        let z_cal = calibration.logit(z_raw)?;
        rows.push(PredictionRow {
            edge,
            z_raw,
            z_cal,
            p_raw: sigmoid(z_raw),
            p_cal: sigmoid(z_cal),
        });
    }
    rows.sort_by(|a, b| a.edge.cmp(&b.edge));
    let mut common = String::new();
    for (base, cost) in &cost_identities {
        common.push_str(base);
        common.push('\t');
        for byte in cost {
            common.push_str(&format!("{byte:02x}"));
        }
        common.push('\n');
    }
    let mut raw_text = common.clone();
    let mut cal_text = common;
    for r in &rows {
        let e = &r.edge;
        raw_text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:016x}\t{:016x}\n",
            e.base_instance,
            e.instance,
            e.from,
            e.to,
            r.z_raw.to_bits(),
            r.p_raw.to_bits()
        ));
        cal_text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{:016x}\t{:016x}\n",
            e.base_instance,
            e.instance,
            e.from,
            e.to,
            r.z_cal.to_bits(),
            r.p_cal.to_bits()
        ));
    }
    let raw_identity = artifact(
        ArtifactKind::RawScores,
        &[&ids.model.sha256, raw_text.as_bytes()],
    )?;
    let calibrated_identity = artifact(
        ArtifactKind::CalibratedScores,
        &[&ids.model.sha256, &calibrator.sha256, cal_text.as_bytes()],
    )?;
    Ok(PredictionBatch {
        kind,
        identities: ids.clone(),
        calibrator,
        calibration_status: calibration.status(),
        raw_identity,
        calibrated_identity,
        cost_identities,
        rows,
    })
}
pub struct FrozenModel {
    trained: Trained,
    calibration: constrained::Calibration,
    calibrator: ArtifactIdentity,
}
pub struct CalibrationResult {
    pub frozen: FrozenModel,
    pub predictions: PredictionBatch,
}
impl Trained {
    /// SOURCE: Read-only parameters/reports for the source-bound fit artifact.
    pub fn fitted_model(&self) -> &FittedModel {
        &self.model
    }
    /// PROPOSED: Consuming self makes a second calibration/refit unavailable.
    pub fn calibrate(self, view: CalibrationView<'_>) -> Result<CalibrationResult, Error> {
        self.calibrate_with_monitor(view, &mut constrained::FitMonitor::registered())
    }
    /// PROPOSED: A resource signal asserts caller-controlled cleanup, not proof.
    /// Complete raw inference is checked before any identity-calibration recovery.
    pub fn calibrate_with_monitor(
        self,
        view: CalibrationView<'_>,
        monitor: &mut constrained::FitMonitor<'_>,
    ) -> Result<CalibrationResult, Error> {
        baseline_available(&self.model, view.data)?;
        let logits = cv::FitBackend::raw_logits(
            &mut PredictionBackend::inference(),
            &self.model,
            view.data,
        )?;
        if logits.len() != view.labels.len() {
            return Err(Error::Input("calibration cardinality"));
        }
        let mut text = String::new();
        let mut rows = Vec::new();
        for ((r, y), z) in view
            .data
            .rows()
            .iter()
            .zip(view.labels)
            .zip(logits.iter().copied())
        {
            finite(z)?;
            rows.push(constrained::ScalarRow {
                base_id: r.base_instance.clone(),
                u: r.from,
                v: r.to,
                x: z,
                y: *y != EdgeLabel::No,
            });
        }
        let scalars = constrained::ScalarData::new(constrained::InputKind::FrozenRawLogit, rows)?;
        for r in scalars.rows() {
            text.push_str(&format!(
                "{}\t{}\t{}\t{:016x}\t{}\n",
                r.base_id,
                r.u,
                r.v,
                r.x.to_bits(),
                u8::from(r.y)
            ));
        }
        let calibration = constrained::calibrate_with_monitor(&scalars, monitor)?;
        let p = calibration.parameters();
        let parameters = format!(
            "{}\t{:016x}\t{:016x}",
            calibration.status().as_str(),
            p.slope.to_bits(),
            p.intercept.to_bits()
        );
        let calibrator = artifact(
            ArtifactKind::Calibrator,
            &[
                &self.identities.model.sha256,
                parameters.as_bytes(),
                text.as_bytes(),
            ],
        )?;
        let predictions = batch(
            self.kind,
            &self.identities,
            calibrator,
            &calibration,
            view.data,
            logits,
            BTreeMap::new(),
        )?;
        Ok(CalibrationResult {
            frozen: FrozenModel {
                trained: self,
                calibration,
                calibrator,
            },
            predictions,
        })
    }
}
impl FrozenModel {
    /// SOURCE: Recording the artifact cannot mutate or refit the frozen model.
    pub fn fitted_model(&self) -> &FittedModel {
        &self.trained.model
    }
    pub fn identities(&self) -> &ModelIdentities {
        &self.trained.identities
    }
    pub fn calibration(&self) -> &constrained::Calibration {
        &self.calibration
    }
    pub fn calibrator_identity(&self) -> ArtifactIdentity {
        self.calibrator
    }
    /// SOURCE: Cost/feature provenance comes from the retained immutable G08-05 table.
    pub fn predict_table(
        &self,
        stage: cv::DataStage,
        base_id: &str,
        instance_id: &str,
        table: &features::FeatureTable,
    ) -> Result<PredictionBatch, Error> {
        if !matches!(
            stage,
            cv::DataStage::SolverValidation | cv::DataStage::Final
        ) {
            return Err(Error::Input("frozen inference stage"));
        }
        let mut edges = Vec::new();
        let mut values = Vec::new();
        for row in table.rows() {
            let [u, v] = row.endpoints();
            edges.push(EdgeRow {
                base_instance: base_id.into(),
                instance: instance_id.into(),
                from: u as u32,
                to: v as u32,
            });
            values.extend_from_slice(row.values());
        }
        let data = MaskedDataset::new(variants::feature_columns(), edges, values)
            .map_err(|e| Error::Cv(cv::Integrity::Backend(e)))?;
        validate_primary(
            &data,
            &[PrimaryBase {
                base_instance: base_id.into(),
                instance: instance_id.into(),
                vertices: table.raw().costs().n() as u32,
            }],
        )?;
        baseline_available(&self.trained.model, &data)?;
        let logits = cv::FitBackend::raw_logits(
            &mut PredictionBackend::inference(),
            &self.trained.model,
            &data,
        )?;
        let cost = cost_digest(table.raw().costs())?;
        batch(
            self.trained.kind,
            &self.trained.identities,
            self.calibrator,
            &self.calibration,
            &data,
            logits,
            BTreeMap::from([(base_id.into(), cost)]),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BinSums {
    pub edges: usize,
    pub weight: f64,
    pub probability_sum: f64,
    pub positive_sum: f64,
    pub mean_probability: Option<f64>,
    pub observed_rate: Option<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct StageMetrics {
    pub log_loss_clipped_nats: f64,
    pub brier_unclipped: f64,
    pub average_precision_or_na: Option<f64>,
    pub bins: [BinSums; 10],
    pub weighted_absolute_calibration_error: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BaseMetrics {
    pub base_id: String,
    pub edges: usize,
    pub positive: usize,
    pub negative: usize,
    pub all: usize,
    pub some: usize,
    pub no: usize,
    pub prevalence: f64,
    pub log_loss_raw_clipped_nats: f64,
    pub log_loss_calibrated_clipped_nats: f64,
    pub brier_raw_unclipped: f64,
    pub brier_calibrated_unclipped: f64,
    pub average_precision_raw_or_na: Option<f64>,
    pub average_precision_calibrated_or_na: Option<f64>,
    pub raw: StageMetrics,
    pub calibrated: StageMetrics,
    pub raw_identity: ArtifactIdentity,
    pub calibrated_identity: ArtifactIdentity,
}
fn average_precision(scores: &[(f64, bool)]) -> Option<f64> {
    let positives = scores.iter().filter(|r| r.1).count();
    if positives == 0 || positives == scores.len() {
        return None;
    }
    let mut order = scores.to_vec();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut i = 0;
    let mut seen = 0;
    let mut tp = 0;
    let mut ap = 0.0;
    while i < order.len() {
        let mut end = i + 1;
        while end < order.len() && order[end].0 == order[i].0 {
            end += 1;
        }
        let added = order[i..end].iter().filter(|r| r.1).count();
        seen += end - i;
        tp += added;
        ap += (added as f64 / positives as f64) * (tp as f64 / seen as f64);
        i = end;
    }
    Some(ap)
}
fn stage_metrics(scores: &[(f64, bool)]) -> StageMetrics {
    let n = scores.len() as f64;
    let mut bins = std::array::from_fn(|_| BinSums {
        edges: 0,
        weight: 0.0,
        probability_sum: 0.0,
        positive_sum: 0.0,
        mean_probability: None,
        observed_rate: None,
    });
    let mut loss = 0.0;
    let mut brier = 0.0;
    for &(p, y) in scores {
        let q = p.clamp(LOSS_EPSILON, 1.0 - LOSS_EPSILON);
        let yf = f64::from(u8::from(y));
        loss += if y { -q.ln() / n } else { -(1.0 - q).ln() / n };
        brier += (p - yf).powi(2) / n;
        // SOURCE: R20 uses [0,.1),...,[.9,1]. Exact stored cutpoints
        // enter the bin on their right; 1 remains in the final bin. Compare
        // directly: multiplication can round a predecessor across an edge.
        let b = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]
            .partition_point(|&cutpoint| p >= cutpoint);
        bins[b].edges += 1;
        bins[b].weight += 1.0 / n;
        bins[b].probability_sum += p / n;
        bins[b].positive_sum += yf / n;
    }
    let mut error = 0.0;
    for b in &mut bins {
        if b.edges > 0 {
            b.mean_probability = Some(b.probability_sum / b.weight);
            b.observed_rate = Some(b.positive_sum / b.weight);
            error += (b.probability_sum - b.positive_sum).abs();
        }
    }
    StageMetrics {
        log_loss_clipped_nats: loss,
        brier_unclipped: brier,
        average_precision_or_na: average_precision(scores),
        bins,
        weighted_absolute_calibration_error: error,
    }
}
/// SOURCE: One row per complete primary base; no pooling edges across bases.
pub fn metrics(
    predictions: &PredictionBatch,
    labels: &[(EdgeRow, EdgeLabel)],
) -> Result<Vec<BaseMetrics>, Error> {
    if predictions.rows.is_empty() {
        return Err(Error::Input("empty metric population"));
    }
    let mut ys = BTreeMap::new();
    for (r, y) in labels {
        if *y == EdgeLabel::Unknown || ys.insert(r, *y).is_some() {
            return Err(Error::Input("unknown/duplicate metric label"));
        }
    }
    if ys.len() != predictions.rows.len() {
        return Err(Error::Input("metric cardinality"));
    }
    let mut groups: BTreeMap<&str, Vec<(&PredictionRow, EdgeLabel)>> = BTreeMap::new();
    for r in &predictions.rows {
        let y = *ys
            .get(&r.edge)
            .ok_or(Error::Input("metric label identity"))?;
        if !r.p_raw.is_finite()
            || !r.p_cal.is_finite()
            || !(0.0..=1.0).contains(&r.p_raw)
            || !(0.0..=1.0).contains(&r.p_cal)
        {
            return Err(Error::Input("metric probability"));
        }
        groups
            .entry(&r.edge.base_instance)
            .or_default()
            .push((r, y));
    }
    let mut out = Vec::new();
    for (base, rows) in groups {
        let all = rows.iter().filter(|r| r.1 == EdgeLabel::All).count();
        let some = rows.iter().filter(|r| r.1 == EdgeLabel::Some).count();
        let no = rows.len() - all - some;
        let scores = |cal| {
            rows.iter()
                .map(|(r, y)| (if cal { r.p_cal } else { r.p_raw }, *y != EdgeLabel::No))
                .collect::<Vec<_>>()
        };
        let raw = stage_metrics(&scores(false));
        let calibrated = stage_metrics(&scores(true));
        out.push(BaseMetrics {
            base_id: base.into(),
            edges: rows.len(),
            positive: all + some,
            negative: no,
            all,
            some,
            no,
            prevalence: (all + some) as f64 / rows.len() as f64,
            log_loss_raw_clipped_nats: raw.log_loss_clipped_nats,
            log_loss_calibrated_clipped_nats: calibrated.log_loss_clipped_nats,
            brier_raw_unclipped: raw.brier_unclipped,
            brier_calibrated_unclipped: calibrated.brier_unclipped,
            average_precision_raw_or_na: raw.average_precision_or_na,
            average_precision_calibrated_or_na: calibrated.average_precision_or_na,
            raw,
            calibrated,
            raw_identity: predictions.raw_identity,
            calibrated_identity: predictions.calibrated_identity,
        });
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Learned(variants::Variant),
    Nn,
    AlphaBaseline,
    None,
    Random,
}
impl Method {
    pub fn id(self) -> &'static str {
        match self {
            Self::Learned(v) => v.id(),
            Self::Nn => "NN",
            Self::AlphaBaseline => "ALPHA_BASELINE",
            Self::None => "NONE",
            Self::Random => "RANDOM",
        }
    }
}
fn cost_digest(costs: &raw::StudyCosts) -> Result<Digest, Error> {
    restricted::original_costs_digest(restricted::OriginalCosts {
        n: costs.n(),
        row_major: costs.original(),
    })
    .map(|d| d.0)
    .map_err(|_| Error::Input("original costs"))
}
#[derive(Clone, Debug, PartialEq)]
enum OrderKey {
    Integer(u64),
    Probability(f64),
    Random(Digest),
}
fn key_cmp(a: &OrderKey, b: &OrderKey) -> std::cmp::Ordering {
    match (a, b) {
        (OrderKey::Integer(a), OrderKey::Integer(b)) => a.cmp(b),
        (OrderKey::Probability(a), OrderKey::Probability(b)) => {
            b.partial_cmp(a).expect("finite probability")
        }
        (OrderKey::Random(a), OrderKey::Random(b)) => a.cmp(b),
        _ => unreachable!("one method per table"),
    }
}
pub struct RowRanking {
    method: Method,
    base_id: String,
    n: usize,
    cost: Digest,
    rows: Vec<Vec<(usize, OrderKey)>>,
}
impl RowRanking {
    pub fn method(&self) -> Method {
        self.method
    }
    pub fn rows(&self) -> Vec<Vec<usize>> {
        self.rows
            .iter()
            .map(|r| r.iter().map(|r| r.0).collect())
            .collect()
    }
    pub fn from_features(
        method: Method,
        base_id: &str,
        table: &features::FeatureTable,
        predictions: Option<&PredictionBatch>,
    ) -> Result<Self, Error> {
        if !valid_id(base_id) {
            return Err(Error::Input("ranking base identity"));
        }
        let raw = table.raw();
        let costs = raw.costs();
        let n = costs.n();
        let cost = cost_digest(costs)?;
        let alpha = if method == Method::AlphaBaseline {
            match table.exact_group(features::OptionalGroup::Alpha) {
                Some(features::ExactGroup::Alpha { baseline, .. }) => {
                    let upper = (0..n)
                        .flat_map(|u| {
                            (u + 1..n).map(move |v| costs.cost(u, v).expect("admitted costs"))
                        })
                        .collect::<Vec<_>>();
                    if baseline.one_tree().root() != 0
                        || baseline.one_tree().city_count() as usize != n
                        || baseline.one_tree().source_matrix_hash()
                            != catalog::hash_matrix(n as u16, &upper)
                    {
                        return Err(Error::Input("exact alpha provenance"));
                    }
                    Some(baseline)
                }
                _ => return Err(Error::AlphaUnavailable),
            }
        } else {
            None
        };
        let mut probabilities = BTreeMap::new();
        if let Method::Learned(v) = method {
            let p =
                predictions.ok_or(Error::Input("model unavailable; no learned substitution"))?;
            if p.kind != cv::ModelKind::Sre(v)
                || p.cost_identities.get(base_id) != Some(&cost)
                || p.rows.len() != n * (n - 1) / 2
            {
                return Err(Error::Input("model/cost/method identity"));
            }
            for r in &p.rows {
                if r.edge.base_instance != base_id
                    || r.edge.from >= r.edge.to
                    || r.edge.to as usize >= n
                    || !r.p_cal.is_finite()
                    || !(0.0..=1.0).contains(&r.p_cal)
                    || probabilities
                        .insert((r.edge.from as usize, r.edge.to as usize), r.p_cal)
                        .is_some()
                {
                    return Err(Error::Input("complete finite learned row"));
                }
            }
        }
        let mut rows = Vec::new();
        for u in 0..n {
            let mut row = Vec::new();
            for v in 0..n {
                if u == v {
                    continue;
                }
                let (a, b) = (u.min(v), u.max(v));
                let key = match method {
                    Method::Learned(_) => OrderKey::Probability(
                        *probabilities
                            .get(&(a, b))
                            .ok_or(Error::Input("missing learned edge"))?,
                    ),
                    Method::Nn => {
                        OrderKey::Integer(costs.cost(u, v).map_err(|_| Error::Input("cost edge"))?)
                    }
                    Method::AlphaBaseline => OrderKey::Integer(
                        alpha
                            .expect("alpha admitted")
                            .alpha(u as u16, v as u16)
                            .ok_or(Error::Input("alpha edge"))?,
                    ),
                    Method::None => OrderKey::Integer(v as u64),
                    Method::Random => OrderKey::Random(
                        identity::random_pair_priority(base_id, a as u64, b as u64)
                            .map_err(|_| Error::Identity)?,
                    ),
                };
                row.push((v, key));
            }
            row.sort_by(|a, b| key_cmp(&a.1, &b.1).then(a.0.cmp(&b.0)));
            rows.push(row);
        }
        Ok(Self {
            method,
            base_id: base_id.into(),
            n,
            cost,
            rows,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutoffTie {
    pub vertex: usize,
    pub tied_neighbors: usize,
    pub selected_from_tie: usize,
}
pub struct CandidateMask {
    method: Method,
    base_id: String,
    n: usize,
    k: usize,
    kept_per_row: usize,
    actual_edges: usize,
    density: f64,
    min_degree: usize,
    mean_degree: f64,
    max_degree: usize,
    full_trivial: bool,
    cutoff_ties: Vec<CutoffTie>,
    identity: restricted::InputIdentity,
    artifact: ArtifactIdentity,
    allowed: Vec<bool>,
}
impl CandidateMask {
    pub fn allowed(&self) -> &[bool] {
        &self.allowed
    }
    pub fn method(&self) -> Method {
        self.method
    }
    pub fn base_id(&self) -> &str {
        &self.base_id
    }
    pub fn n(&self) -> usize {
        self.n
    }
    pub fn k(&self) -> usize {
        self.k
    }
    pub fn kept_per_row(&self) -> usize {
        self.kept_per_row
    }
    pub fn actual_edges(&self) -> usize {
        self.actual_edges
    }
    pub fn density(&self) -> f64 {
        self.density
    }
    pub fn degree_summary(&self) -> (usize, f64, usize) {
        (self.min_degree, self.mean_degree, self.max_degree)
    }
    pub fn full_trivial(&self) -> bool {
        self.full_trivial
    }
    pub fn cutoff_ties(&self) -> &[CutoffTie] {
        &self.cutoff_ties
    }
    pub fn identity(&self) -> restricted::InputIdentity {
        self.identity
    }
    pub fn artifact_identity(&self) -> ArtifactIdentity {
        self.artifact
    }
    pub fn from_ranking(order: &RowRanking, k: usize) -> Result<Self, Error> {
        if !CANDIDATE_K.contains(&k) {
            return Err(Error::Input("unregistered candidate k"));
        }
        let n = order.n;
        let keep = k.min(n - 1);
        let mut allowed = vec![false; n * n];
        let mut ties = Vec::new();
        for (u, row) in order.rows.iter().enumerate() {
            if row.len() != n - 1 {
                return Err(Error::Input("incomplete ranking"));
            }
            for &(v, _) in &row[..keep] {
                allowed[u * n + v] = true;
                allowed[v * n + u] = true;
            }
            if keep < row.len() && row[keep - 1].1 == row[keep].1 {
                let key = &row[keep - 1].1;
                ties.push(CutoffTie {
                    vertex: u,
                    tied_neighbors: row.iter().filter(|r| &r.1 == key).count(),
                    selected_from_tie: row[..keep].iter().filter(|r| &r.1 == key).count(),
                });
            }
        }
        let mut h = CanonicalSha256::new();
        h.update(b"loomlab-r10-symmetric-mask-v1\0")
            .map_err(|_| Error::Identity)?;
        h.update(&(n as u64).to_le_bytes())
            .map_err(|_| Error::Identity)?;
        for &a in &allowed {
            h.update(&[u8::from(a)]).map_err(|_| Error::Identity)?;
        }
        let identity = restricted::InputIdentity {
            evaluator_version: restricted::RESTRICTED_MASK_VERSION,
            costs: restricted::Digest(order.cost),
            mask: restricted::Digest(h.finish()),
        };
        let degrees = (0..n)
            .map(|u| allowed[u * n..(u + 1) * n].iter().filter(|&&x| x).count())
            .collect::<Vec<_>>();
        let edges = degrees.iter().sum::<usize>() / 2;
        let artifact = artifact(
            ArtifactKind::Candidates,
            &[
                order.method.id().as_bytes(),
                order.base_id.as_bytes(),
                &(k as u64).to_le_bytes(),
                &identity.costs.0,
                &identity.mask.0,
            ],
        )?;
        Ok(Self {
            method: order.method,
            base_id: order.base_id.clone(),
            n,
            k,
            kept_per_row: keep,
            actual_edges: edges,
            density: edges as f64 / (n * (n - 1) / 2) as f64,
            min_degree: *degrees.iter().min().expect("nonempty"),
            mean_degree: (2 * edges) as f64 / n as f64,
            max_degree: *degrees.iter().max().expect("nonempty"),
            full_trivial: keep == n - 1,
            cutoff_ties: ties,
            identity,
            artifact,
            allowed,
        })
    }
}
/// PROPOSED: Descriptive baseline ranking AP is independent of the learned map.
/// NN uses the registered mean endpoint rank; alpha uses the exact integer score.
pub fn baseline_ranking_average_precision(
    method: Method,
    base_id: &str,
    table: &features::FeatureTable,
    labels: &[(u32, u32, EdgeLabel)],
) -> Result<Option<f64>, Error> {
    if !matches!(method, Method::Nn | Method::AlphaBaseline) {
        return Err(Error::Input("baseline ranking AP method"));
    }
    let order = RowRanking::from_features(method, base_id, table, None)?;
    if labels.len() != order.n * (order.n - 1) / 2 {
        return Err(Error::Input("baseline ranking AP cardinality"));
    }
    let mut seen = BTreeSet::new();
    let mut scores = Vec::new();
    for &(u, v, y) in labels {
        if u >= v || v as usize >= order.n || y == EdgeLabel::Unknown || !seen.insert((u, v)) {
            return Err(Error::Input("baseline ranking AP identity"));
        }
        let x = match method {
            Method::Nn => table
                .raw()
                .rank(u as usize, v as usize)
                .and_then(|a| {
                    table
                        .raw()
                        .rank(v as usize, u as usize)
                        .and_then(|b| a.add(b)?.div(raw::Rational::integer(2)))
                })
                .and_then(raw::Rational::finite)
                .map_err(|_| Error::Input("NN mean rank"))?,
            Method::AlphaBaseline => match &order.rows[u as usize]
                .iter()
                .find(|r| r.0 == v as usize)
                .ok_or(Error::Input("alpha AP edge"))?
                .1
            {
                OrderKey::Integer(x) => *x as f64,
                _ => unreachable!("exact alpha integer"),
            },
            _ => unreachable!("baseline method"),
        };
        scores.push((-x, y != EdgeLabel::No));
    }
    Ok(average_precision(&scores))
}
#[derive(Clone, Debug, PartialEq)]
pub struct Recall {
    pub union_numerator: usize,
    pub union_denominator: usize,
    pub union_recall: Option<f64>,
    pub mandatory_numerator: usize,
    pub mandatory_denominator: usize,
    pub mandatory_recall: Option<f64>,
}
pub fn recall(mask: &CandidateMask, labels: &[(u32, u32, EdgeLabel)]) -> Result<Recall, Error> {
    if labels.len() != mask.n * (mask.n - 1) / 2 {
        return Err(Error::Input("recall cardinality"));
    }
    let mut seen = BTreeSet::new();
    let (mut un, mut ud, mut an, mut ad) = (0, 0, 0, 0);
    for &(u, v, y) in labels {
        if u >= v || v as usize >= mask.n || y == EdgeLabel::Unknown || !seen.insert((u, v)) {
            return Err(Error::Input("recall identity/unknown"));
        }
        let present = usize::from(mask.allowed[u as usize * mask.n + v as usize]);
        if y != EdgeLabel::No {
            ud += 1;
            un += present;
        }
        if y == EdgeLabel::All {
            ad += 1;
            an += present;
        }
    }
    Ok(Recall {
        union_numerator: un,
        union_denominator: ud,
        union_recall: (ud > 0).then(|| un as f64 / ud as f64),
        mandatory_numerator: an,
        mandatory_denominator: ad,
        mandatory_recall: (ad > 0).then(|| an as f64 / ad as f64),
    })
}
/// PROPOSED: Caller authenticates this separately completed exact-teacher receipt.
/// Witness recost checks feasibility/identity, not a proof of global optimality.
pub struct AdmittedOptimum {
    reference: restricted::OptimumReference,
}
impl AdmittedOptimum {
    pub fn from_separate_exact_result(
        costs: &raw::StudyCosts,
        result: &exact::ExactTourSolution,
        evidence: Digest,
    ) -> Result<Self, Error> {
        if evidence == [0; 32] {
            return Err(Error::Input("missing separate exact admission evidence"));
        }
        let n = costs.n();
        if result.tour.len() != n || result.tour.first() != Some(&0) {
            return Err(Error::Input("exact witness"));
        }
        let mut seen = BTreeSet::new();
        let mut sum = 0u64;
        for i in 0..n {
            let u = result.tour[i] as usize;
            let v = result.tour[(i + 1) % n] as usize;
            if u >= n || v >= n || !seen.insert(u) {
                return Err(Error::Input("exact witness"));
            }
            sum = sum
                .checked_add(
                    costs
                        .cost(u, v)
                        .map_err(|_| Error::Input("exact witness"))?,
                )
                .ok_or(Error::Input("exact cost overflow"))?;
        }
        if sum != result.cost {
            return Err(Error::Input("exact witness recost"));
        }
        Ok(Self {
            reference: restricted::OptimumReference {
                costs: restricted::Digest(cost_digest(costs)?),
                cost: result.cost,
                evidence: restricted::Digest(evidence),
            },
        })
    }
}
/// SOURCE: No call computes/invents OPT from predictions, alpha, or a mask.
/// UNKNOWN and correctness STOP remain typed evaluator outcomes, never zero.
pub fn containment(
    costs: &raw::StudyCosts,
    mask: &CandidateMask,
    opt: Option<&AdmittedOptimum>,
    limits: restricted::Limits,
) -> Result<restricted::Evaluation, Error> {
    if mask.n != costs.n() || mask.identity.costs.0 != cost_digest(costs)? {
        return Err(Error::Input("containment cost/mask identity"));
    }
    let result = restricted::evaluate_restricted_mask(
        restricted::OriginalCosts {
            n: costs.n(),
            row_major: costs.original(),
        },
        &mask.allowed,
        opt.map(|o| o.reference),
        limits,
    );
    if result.identity != Some(mask.identity) {
        return Err(Error::Input("evaluator mask identity"));
    }
    Ok(result)
}

#[cfg(test)]
#[path = "tests/prediction.rs"]
mod tests;

// PROPOSED: G09-03 own QUAL controls; no production admission change.
#[cfg(test)]
#[path = "tests/g09_calibration_provenance.rs"]
pub(super) mod g09_provenance_tests;
