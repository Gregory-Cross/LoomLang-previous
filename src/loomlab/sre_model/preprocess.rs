//! PROPOSED: Fold-local numerical bridge for M's R1 preprocessing contract.
//! Caller manifests/bindings are data, not authenticated study admission.
//! CV selection, calibration, capacity variants and process limits are external.
use super::data::{resolve_interactions, validate_columns};
use super::fit_control::{FitControl, FitFailure, FitPhase};
use super::{
    Dataset, EdgeLabel, EdgeRow, FitConfig, FitReport, FitResult, ImportLimits, Interaction, Model,
    ModelError, ObservationWeighting, Scaling, SplitPlan, Target, finite, valid_identity,
    valid_name,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureKind {
    Required,
    Optional,
    MissingIndicator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureColumn {
    pub name: String,
    pub group: String,
    pub kind: FeatureKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskedDataset {
    features: Vec<FeatureColumn>,
    rows: Vec<EdgeRow>,
    values: Vec<Option<f64>>,
}

impl MaskedDataset {
    /// PROPOSED: Undirected canonical primary edges. Optional groups are atomic;
    /// each has one always-observed 0/1 missing indicator. No NaN sentinel.
    pub fn new(
        features: Vec<FeatureColumn>,
        rows: Vec<EdgeRow>,
        values: Vec<Option<f64>>,
    ) -> Result<Self, ModelError> {
        validate_features(&features)?;
        let names = features.iter().map(|f| f.name.clone()).collect();
        Dataset::new(
            names,
            rows.clone(),
            values.iter().map(|v| v.unwrap_or(0.0)).collect(),
            vec![EdgeLabel::Unknown; rows.len()],
        )?;
        if rows.iter().any(|r| r.from >= r.to) {
            return Err(ModelError::InvalidData(
                "canonical undirected edge required".into(),
            ));
        }
        for row in values.chunks_exact(features.len()) {
            validate_record(&features, row)?;
        }
        Ok(Self {
            features,
            rows,
            values,
        })
    }
    pub fn features(&self) -> &[FeatureColumn] {
        &self.features
    }
    pub fn rows(&self) -> &[EdgeRow] {
        &self.rows
    }
    pub fn row_values(&self, i: usize) -> Option<&[Option<f64>]> {
        let n = self.features.len();
        (i < self.rows.len()).then(|| &self.values[i * n..(i + 1) * n])
    }
}

fn validate_features(features: &[FeatureColumn]) -> Result<(), ModelError> {
    validate_columns(&features.iter().map(|f| f.name.clone()).collect::<Vec<_>>())?;
    let mut groups: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for f in features {
        if !valid_name(&f.group) {
            return Err(ModelError::InvalidData("feature group".into()));
        }
        let g = groups.entry(&f.group).or_default();
        match f.kind {
            FeatureKind::Required => g.0 += 1,
            FeatureKind::Optional => g.1 += 1,
            FeatureKind::MissingIndicator => g.2 += 1,
        }
    }
    if groups
        .values()
        .any(|&(r, o, m)| !((r > 0 && o == 0 && m == 0) || (r == 0 && m == 1)))
    {
        return Err(ModelError::InvalidData(
            "group must be required, optional with one indicator, or indicator-only".into(),
        ));
    }
    Ok(())
}

fn validate_record(features: &[FeatureColumn], raw: &[Option<f64>]) -> Result<(), ModelError> {
    if raw.len() != features.len() || raw.iter().flatten().any(|v| !v.is_finite()) {
        return Err(ModelError::InvalidData(
            "feature shape/nonfinite value".into(),
        ));
    }
    let mut states = BTreeMap::new();
    for (f, x) in features.iter().zip(raw) {
        match f.kind {
            FeatureKind::Required if x.is_none() => {
                return Err(ModelError::InvalidData("required feature missing".into()));
            }
            FeatureKind::Optional => {
                if let Some(old) = states.insert(&f.group, x.is_some()) {
                    if old != x.is_some() {
                        return Err(ModelError::InvalidData("partial optional group".into()));
                    }
                }
            }
            _ => {}
        }
    }
    for (f, x) in features.iter().zip(raw) {
        if f.kind == FeatureKind::MissingIndicator {
            // PROPOSED: STATUS_ONLY retains indicators after numeric operands
            // are omitted by the variant builder. They stay observed and binary.
            let valid = (*x == Some(0.0) || *x == Some(1.0))
                && states
                    .get(&f.group)
                    .is_none_or(|present| *x == Some(if *present { 0.0 } else { 1.0 }));
            if !valid {
                return Err(ModelError::InvalidData(
                    "invalid missing indicator or original mask disagreement".into(),
                ));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimaryBase {
    pub base_instance: String,
    pub instance: String,
    pub vertices: u32,
}

/// PROPOSED: Identity labels supplied by the custodian. Hash strings are checked
/// for shape and roundtrip equality; this does not authenticate their content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformBinding {
    pub protocol: String,
    pub protocol_sha256: String,
    pub registry_sha256: String,
    pub manifest_sha256: String,
    pub source_sha256: String,
    pub fold: String,
}

impl TransformBinding {
    fn validate(&self) -> Result<(), ModelError> {
        let hash = |s: &str| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        if !valid_name(&self.protocol)
            || !valid_name(&self.fold)
            || !hash(&self.protocol_sha256)
            || !hash(&self.registry_sha256)
            || !hash(&self.manifest_sha256)
            || !hash(&self.source_sha256)
        {
            return Err(ModelError::InvalidConfiguration("transform binding".into()));
        }
        Ok(())
    }
}

fn primary_rows(data: &MaskedDataset, manifest: &[PrimaryBase]) -> Result<Vec<usize>, ModelError> {
    let mut bases = BTreeMap::new();
    let mut instances = BTreeSet::new();
    for b in manifest {
        if !valid_identity(&b.base_instance)
            || !valid_identity(&b.instance)
            || b.vertices < 2
            || bases.insert(&b.base_instance, b).is_some()
            || !instances.insert(&b.instance)
        {
            return Err(ModelError::InvalidData("primary manifest".into()));
        }
    }
    if bases.is_empty() {
        return Err(ModelError::NoTrainingRows);
    }
    let mut selected = Vec::new();
    let mut counts = BTreeMap::new();
    for (i, r) in data.rows.iter().enumerate() {
        if let Some(b) = bases.get(&r.base_instance) {
            if r.instance != b.instance || r.to >= b.vertices {
                return Err(ModelError::InvalidData(
                    "primary instance/endpoint mismatch or sibling".into(),
                ));
            }
            selected.push(i);
            *counts.entry(&r.base_instance).or_insert(0_u64) += 1;
        }
    }
    for b in manifest {
        let n = u64::from(b.vertices);
        if counts.get(&b.base_instance).copied().unwrap_or(0) != n * (n - 1) / 2 {
            return Err(ModelError::InvalidData(
                "incomplete primary edge table".into(),
            ));
        }
    }
    selected.sort_by(|&a, &b| {
        let a = &data.rows[a];
        let b = &data.rows[b];
        (&a.base_instance, a.from, a.to).cmp(&(&b.base_instance, b.from, b.to))
    });
    Ok(selected)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermExpression {
    Main(usize),
    Product(usize, usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropReason {
    Retained,
    AllMissing,
    Constant,
    ParentDropped,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TermMoments {
    pub name: String,
    pub expression: TermExpression,
    pub mean: Option<f64>,
    pub scale: Option<f64>,
    pub observed_bases: usize,
    pub observed_rows: usize,
    pub disposition: DropReason,
}

impl TermMoments {
    pub fn imputation_value(&self) -> f64 {
        self.mean.unwrap_or(0.0)
    }
    fn standardize(&self, x: f64) -> Result<f64, ModelError> {
        finite(
            finite(
                x - self
                    .mean
                    .ok_or_else(|| ModelError::InvalidModel("no observed mean".into()))?,
            )? / self
                .scale
                .ok_or_else(|| ModelError::InvalidModel("no scale".into()))?,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreprocessingSnapshot {
    pub version: u32,
    pub binding: TransformBinding,
    pub features: Vec<FeatureColumn>,
    pub terms: Vec<TermMoments>,
    pub training_rows: usize,
    pub training_bases: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrozenPreprocessor {
    snapshot: PreprocessingSnapshot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransformedRow {
    pub values: Vec<f64>,
    pub new_missing_columns: Vec<String>,
    pub changed_dropped_columns: Vec<String>,
}

fn moments(
    name: String,
    expression: TermExpression,
    observations: &[(String, f64)],
    control: &mut FitControl<'_>,
) -> Result<TermMoments, ModelError> {
    let mut counts = BTreeMap::new();
    for (ordinal, (b, _)) in observations.iter().enumerate() {
        control.checkpoint(FitPhase::Preprocessing, 0, ordinal)?;
        *counts.entry(b).or_insert(0_usize) += 1;
    }
    let mut term = TermMoments {
        name,
        expression,
        mean: None,
        scale: None,
        observed_bases: counts.len(),
        observed_rows: observations.len(),
        disposition: DropReason::AllMissing,
    };
    if observations.is_empty() {
        return Ok(term);
    }
    let first = observations[0].1;
    // SOURCE: Exact equality detects constants without an outcome-tuned epsilon.
    if observations.iter().all(|(_, x)| *x == first) {
        term.mean = Some(first);
        term.scale = Some(0.0);
        term.disposition = DropReason::Constant;
        return Ok(term);
    }
    // PROPOSED: Deterministic two-pass f64 reduction in canonical row order.
    // Each column/product recomputes its own observed base and edge counts.
    let weight = |b: &String| (1.0 / counts.len() as f64) / counts[b] as f64;
    let mut mean = 0.0;
    for (ordinal, (b, x)) in observations.iter().enumerate() {
        control.checkpoint(FitPhase::Preprocessing, 0, ordinal)?;
        mean = finite(mean + finite(weight(b) * x)?)?;
    }
    let mut variance = 0.0;
    for (ordinal, (b, x)) in observations.iter().enumerate() {
        control.checkpoint(FitPhase::Preprocessing, 0, ordinal)?;
        let d = finite(x - mean)?;
        let square = finite(d * d)?;
        if d != 0.0 && square == 0.0 {
            return Err(ModelError::NumericOverflow);
        }
        variance = finite(variance + finite(weight(b) * square)?)?;
    }
    if variance <= 0.0 {
        return Err(ModelError::NumericOverflow);
    }
    term.mean = Some(mean);
    term.scale = Some(finite(variance.sqrt())?);
    term.disposition = DropReason::Retained;
    Ok(term)
}

impl FrozenPreprocessor {
    pub fn fit(
        data: &MaskedDataset,
        manifest: &[PrimaryBase],
        interactions: &[Interaction],
        binding: TransformBinding,
        max_terms: usize,
    ) -> Result<Self, ModelError> {
        Self::fit_monitored(
            data,
            manifest,
            interactions,
            binding,
            max_terms,
            &mut FitControl::unbounded(),
        )
    }
    fn fit_monitored(
        data: &MaskedDataset,
        manifest: &[PrimaryBase],
        interactions: &[Interaction],
        binding: TransformBinding,
        max_terms: usize,
        control: &mut FitControl<'_>,
    ) -> Result<Self, ModelError> {
        control.checkpoint(FitPhase::Preprocessing, 0, 0)?;
        binding.validate()?;
        let n = data.features.len();
        if n.checked_add(interactions.len())
            .is_none_or(|k| k > max_terms)
        {
            return Err(ModelError::InvalidConfiguration(
                "preprocessing term limit".into(),
            ));
        }
        let names = data
            .features
            .iter()
            .map(|f| f.name.clone())
            .collect::<Vec<_>>();
        let products = resolve_interactions(&names, interactions)?;
        let selected = primary_rows(data, manifest)?;
        let mut terms = Vec::new();
        for j in 0..n {
            let mut observed = Vec::new();
            for (ordinal, &i) in selected.iter().enumerate() {
                control.checkpoint(FitPhase::Preprocessing, 0, ordinal)?;
                if let Some(value) = data.row_values(i).unwrap()[j] {
                    observed.push((data.rows[i].base_instance.clone(), value));
                }
            }
            terms.push(moments(
                names[j].clone(),
                TermExpression::Main(j),
                &observed,
                control,
            )?);
        }
        for (term, &(a, b)) in interactions.iter().zip(&products) {
            control.checkpoint(FitPhase::Preprocessing, 0, 0)?;
            let expression = TermExpression::Product(a, b);
            if terms[a].disposition != DropReason::Retained
                || terms[b].disposition != DropReason::Retained
            {
                terms.push(TermMoments {
                    name: term.name.clone(),
                    expression,
                    mean: None,
                    scale: None,
                    observed_rows: 0,
                    observed_bases: 0,
                    disposition: DropReason::ParentDropped,
                });
                continue;
            }
            let mut observed = Vec::new();
            for (ordinal, &i) in selected.iter().enumerate() {
                control.checkpoint(FitPhase::Preprocessing, 0, ordinal)?;
                let raw = data.row_values(i).unwrap();
                if let (Some(x), Some(y)) = (raw[a], raw[b]) {
                    observed.push((
                        data.rows[i].base_instance.clone(),
                        finite(terms[a].standardize(x)? * terms[b].standardize(y)?)?,
                    ));
                }
            }
            terms.push(moments(term.name.clone(), expression, &observed, control)?);
        }
        Self::from_snapshot(
            PreprocessingSnapshot {
                version: 1,
                binding,
                features: data.features.clone(),
                terms,
                training_rows: selected.len(),
                training_bases: manifest.len(),
            },
            max_terms,
        )
    }

    pub fn snapshot(&self) -> PreprocessingSnapshot {
        self.snapshot.clone()
    }
    pub fn columns(&self) -> Vec<String> {
        self.snapshot
            .terms
            .iter()
            .filter(|t| t.disposition == DropReason::Retained)
            .map(|t| t.name.clone())
            .collect()
    }
    pub fn from_snapshot(s: PreprocessingSnapshot, max_terms: usize) -> Result<Self, ModelError> {
        s.binding.validate()?;
        validate_features(&s.features)?;
        let n = s.features.len();
        if s.version != 1
            || s.terms.len() < n
            || s.terms.len() > max_terms
            || s.training_bases == 0
            || s.training_bases > s.training_rows
        {
            return Err(ModelError::InvalidModel(
                "preprocessing header/limit".into(),
            ));
        }
        let mut names = BTreeSet::new();
        let mut products = BTreeSet::new();
        for (i, t) in s.terms.iter().enumerate() {
            if !valid_name(&t.name)
                || !names.insert(&t.name)
                || t.observed_bases > s.training_bases
                || t.observed_rows > s.training_rows
                || t.observed_bases > t.observed_rows
            {
                return Err(ModelError::InvalidModel(
                    "preprocessing identity/count".into(),
                ));
            }
            let parent_dropped = match t.expression {
                TermExpression::Main(j) if i < n && j == i && t.name == s.features[i].name => false,
                TermExpression::Product(a, b)
                    if i >= n && a < n && b < n && products.insert((a.min(b), a.max(b))) =>
                {
                    s.terms[a].disposition != DropReason::Retained
                        || s.terms[b].disposition != DropReason::Retained
                }
                _ => return Err(ModelError::InvalidModel("preprocessing expression".into())),
            };
            let mask_valid = match t.expression {
                TermExpression::Main(j) => {
                    s.features[j].kind == FeatureKind::Optional
                        || (t.observed_rows == s.training_rows
                            && t.observed_bases == s.training_bases)
                }
                TermExpression::Product(a, b) if !parent_dropped => {
                    let left = &s.terms[a];
                    let right = &s.terms[b];
                    let subset = t.observed_rows <= left.observed_rows.min(right.observed_rows)
                        && t.observed_bases <= left.observed_bases.min(right.observed_bases);
                    let exact = if a == b {
                        Some(left)
                    } else if s.features[a].kind != FeatureKind::Optional {
                        Some(right)
                    } else if s.features[b].kind != FeatureKind::Optional {
                        Some(left)
                    } else {
                        None
                    };
                    subset
                        && exact.is_none_or(|p| {
                            t.observed_rows == p.observed_rows
                                && t.observed_bases == p.observed_bases
                        })
                }
                _ => true,
            };
            let valid = match t.disposition {
                DropReason::Retained => {
                    !parent_dropped
                        && t.observed_bases > 0
                        && t.mean.is_some_and(f64::is_finite)
                        && t.scale.is_some_and(|x| x.is_finite() && x > 0.0)
                }
                DropReason::Constant => {
                    !parent_dropped
                        && t.observed_bases > 0
                        && t.mean.is_some_and(f64::is_finite)
                        && t.scale == Some(0.0)
                }
                DropReason::AllMissing => {
                    !parent_dropped
                        && t.observed_bases == 0
                        && t.observed_rows == 0
                        && t.mean.is_none()
                        && t.scale.is_none()
                }
                DropReason::ParentDropped => {
                    parent_dropped
                        && t.observed_bases == 0
                        && t.observed_rows == 0
                        && t.mean.is_none()
                        && t.scale.is_none()
                }
            };
            let binary_constant_valid = i >= n
                || s.features[i].kind != FeatureKind::MissingIndicator
                || t.disposition != DropReason::Constant
                || t.mean == Some(0.0)
                || t.mean == Some(1.0);
            if !valid || !mask_valid || !binary_constant_valid {
                return Err(ModelError::InvalidModel(
                    "preprocessing moments/drop rule".into(),
                ));
            }
        }
        Ok(Self { snapshot: s })
    }

    pub fn transform_row(
        &self,
        features: &[FeatureColumn],
        raw: &[Option<f64>],
    ) -> Result<TransformedRow, ModelError> {
        if features != self.snapshot.features {
            return Err(ModelError::InvalidData("frozen feature schema".into()));
        }
        validate_record(features, raw)?;
        let mut row = TransformedRow {
            values: Vec::new(),
            new_missing_columns: Vec::new(),
            changed_dropped_columns: Vec::new(),
        };
        for (j, t) in self.snapshot.terms[..features.len()].iter().enumerate() {
            if raw[j].is_none() && t.observed_rows == self.snapshot.training_rows {
                row.new_missing_columns.push(t.name.clone());
            }
            if t.disposition != DropReason::Retained && raw[j].is_some_and(|x| t.mean != Some(x)) {
                row.changed_dropped_columns.push(t.name.clone());
            }
        }
        for t in &self.snapshot.terms {
            if t.disposition != DropReason::Retained {
                continue;
            }
            let value = match t.expression {
                TermExpression::Main(j) => raw[j],
                TermExpression::Product(a, b) => match (raw[a], raw[b]) {
                    (Some(x), Some(y)) => Some(finite(
                        self.snapshot.terms[a].standardize(x)?
                            * self.snapshot.terms[b].standardize(y)?,
                    )?),
                    _ => None,
                },
            };
            // SOURCE: A missing product imputes its own mean, yielding zero;
            // the product of imputed parents is never treated as observed.
            row.values.push(match value {
                Some(x) => t.standardize(x)?,
                None => 0.0,
            });
        }
        Ok(row)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedFit {
    preprocessing: FrozenPreprocessor,
    result: FitResult,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedModel {
    preprocessing: FrozenPreprocessor,
    model: Model,
    report: FitReport,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedArtifact {
    pub preprocessing: PreprocessingSnapshot,
    pub model_text: String,
    pub report: FitReport,
}

impl PreparedFit {
    /// PROPOSED: One fold/refit, not CV or study admission. Reject incomplete or
    /// unknown training tables before fitting moments. Refit the whole basis.
    pub fn fit(
        data: &MaskedDataset,
        labels: &[EdgeLabel],
        manifest: &[PrimaryBase],
        interactions: &[Interaction],
        binding: TransformBinding,
        l2: f64,
        max_terms: usize,
    ) -> Result<Self, ModelError> {
        Self::fit_controlled(
            data,
            labels,
            manifest,
            interactions,
            binding,
            l2,
            max_terms,
            &mut FitControl::registered(),
        )
        .map_err(|failure| failure.error)
    }
    /// PROPOSED: One cooperative300s attempt including preprocessing. The caller
    /// must separately bind/enforce the G10 worker; controls are single-use.
    pub fn fit_controlled(
        data: &MaskedDataset,
        labels: &[EdgeLabel],
        manifest: &[PrimaryBase],
        interactions: &[Interaction],
        binding: TransformBinding,
        l2: f64,
        max_terms: usize,
        control: &mut FitControl<'_>,
    ) -> Result<Self, FitFailure> {
        let result = (|| {
            control.begin()?;
            Self::fit_monitored(
                data,
                labels,
                manifest,
                interactions,
                binding,
                l2,
                max_terms,
                control,
            )
        })();
        result.map_err(|error| control.failure(error))
    }
    fn fit_monitored(
        data: &MaskedDataset,
        labels: &[EdgeLabel],
        manifest: &[PrimaryBase],
        interactions: &[Interaction],
        binding: TransformBinding,
        l2: f64,
        max_terms: usize,
        control: &mut FitControl<'_>,
    ) -> Result<Self, ModelError> {
        let config = registered_config(l2, max_terms)?;
        if binding.protocol != "SRE-EVAL-0037-R1" {
            return Err(ModelError::InvalidConfiguration(
                "registered protocol version".into(),
            ));
        }
        if labels.len() != data.rows.len() {
            return Err(ModelError::InvalidData("label shape".into()));
        }
        // SOURCE: M failure precedence: check caller-supplied integrity before
        // a local empty-selection return or cancellation/deadline callbacks.
        // The same construction-started timer covers every admission check.
        binding.validate()?;
        if data
            .features
            .len()
            .checked_add(interactions.len())
            .is_none_or(|n| n > max_terms)
        {
            return Err(ModelError::InvalidConfiguration(
                "preprocessing term limit".into(),
            ));
        }
        resolve_interactions(
            &data
                .features
                .iter()
                .map(|f| f.name.clone())
                .collect::<Vec<_>>(),
            interactions,
        )?;
        let selected = primary_rows(data, manifest)?;
        if selected.iter().any(|&i| labels[i] == EdgeLabel::Unknown) {
            return Err(ModelError::InvalidData(
                "incomplete known training labels".into(),
            ));
        }
        control.checkpoint(FitPhase::Admission, 0, 0)?;
        let preprocessing = FrozenPreprocessor::fit_monitored(
            data,
            manifest,
            interactions,
            binding,
            max_terms,
            control,
        )?;
        let mut values = Vec::new();
        for (ordinal, &i) in selected.iter().enumerate() {
            control.checkpoint(FitPhase::Design, 0, ordinal)?;
            values.extend(
                preprocessing
                    .transform_row(&data.features, data.row_values(i).unwrap())?
                    .values,
            );
        }
        let dense = Dataset::new(
            preprocessing.columns(),
            selected.iter().map(|&i| data.rows[i].clone()).collect(),
            values,
            selected.iter().map(|&i| labels[i]).collect(),
        )?;
        let split = SplitPlan::new(
            &dense,
            manifest
                .iter()
                .map(|b| (b.base_instance.clone(), "training".into()))
                .collect(),
        )?;
        let result = super::fit::fit_monitored(&dense, &split, "training", &[], &config, control)?;
        Ok(Self {
            preprocessing,
            result,
        })
    }
    pub fn report(&self) -> &FitReport {
        &self.result.report
    }
    pub fn preprocessing(&self) -> &FrozenPreprocessor {
        &self.preprocessing
    }
    pub fn into_model(self) -> Result<PreparedModel, ModelError> {
        let artifact = PreparedArtifact {
            preprocessing: self.preprocessing.snapshot(),
            model_text: self.result.model.to_text(),
            report: self.result.report,
        };
        let binding = artifact.preprocessing.binding.clone();
        PreparedModel::from_artifact(
            artifact,
            &binding,
            ImportLimits {
                max_bytes: usize::MAX,
                max_terms: usize::MAX,
            },
        )
    }
}

fn registered_config(l2: f64, max_terms: usize) -> Result<FitConfig, ModelError> {
    if ![0.001, 0.01, 0.1, 1.0].contains(&l2) {
        return Err(ModelError::InvalidConfiguration(
            "registered lambda grid".into(),
        ));
    }
    Ok(FitConfig {
        target: Target::AnyOptimalTour,
        scaling: Scaling::None,
        observation_weighting: ObservationWeighting::EqualBaseInstance,
        l2,
        positive_weight: 1.0,
        negative_weight: 1.0,
        max_iterations: 10000,
        gradient_tolerance: 1e-7,
        max_terms,
    })
}

impl PreparedModel {
    pub fn preprocessing(&self) -> &FrozenPreprocessor {
        &self.preprocessing
    }
    pub fn report(&self) -> &FitReport {
        &self.report
    }
    pub fn score_row(
        &self,
        features: &[FeatureColumn],
        raw: &[Option<f64>],
    ) -> Result<(f64, TransformedRow), ModelError> {
        let (z, row) = self.raw_logit_row(features, raw)?;
        Ok((super::sigmoid(z), row))
    }
    pub fn raw_logit_row(
        &self,
        features: &[FeatureColumn],
        raw: &[Option<f64>],
    ) -> Result<(f64, TransformedRow), ModelError> {
        let row = self.preprocessing.transform_row(features, raw)?;
        let z = self
            .model
            .raw_logit_row(&self.preprocessing.columns(), &row.values)?;
        Ok((z, row))
    }
    pub fn artifact(&self) -> PreparedArtifact {
        PreparedArtifact {
            preprocessing: self.preprocessing.snapshot(),
            model_text: self.model.to_text(),
            report: self.report.clone(),
        }
    }
    /// PROPOSED: Structural import checks, not authenticity or custody proof.
    /// The enclosing receiver must bound allocation/decoding of this typed data.
    pub fn from_artifact(
        a: PreparedArtifact,
        expected: &TransformBinding,
        limits: ImportLimits,
    ) -> Result<Self, ModelError> {
        if &a.preprocessing.binding != expected || expected.protocol != "SRE-EVAL-0037-R1" {
            return Err(ModelError::InvalidModel("artifact binding mismatch".into()));
        }
        let preprocessing = FrozenPreprocessor::from_snapshot(a.preprocessing, limits.max_terms)?;
        let model = Model::from_text(&a.model_text, limits)?;
        let r = &a.report;
        if model.columns() != preprocessing.columns()
            || !model.interactions().is_empty()
            || model.config() != &registered_config(model.config().l2, model.config().max_terms)?
            || model.training_partition() != "training"
            || !r.converged
            || r.maximum_absolute_gradient > 1e-7
            || !r.maximum_absolute_gradient.is_finite()
            || r.maximum_absolute_gradient < 0.0
            || r.training_rows != preprocessing.snapshot.training_rows
            || r.training_bases_with_known_rows != preprocessing.snapshot.training_bases
            || r.excluded_unknown_rows != 0
            || r.positive_rows == 0
            || r.negative_rows == 0
            || r.positive_rows.checked_add(r.negative_rows) != Some(r.training_rows)
            || r.iterations > 10000
            || !r.initial_objective.is_finite()
            || r.initial_objective < 0.0
            || !r.final_objective.is_finite()
            || r.final_objective < 0.0
            || !r.step_size.is_finite()
            || r.step_size <= 0.0
        {
            return Err(ModelError::InvalidModel(
                "ineligible fit or mismatched design".into(),
            ));
        }
        Ok(Self {
            preprocessing,
            model,
            report: a.report,
        })
    }
    pub fn coefficient_report(&self) -> Result<String, ModelError> {
        let mut out = format!(
            "PROPOSED: prepared basis v1 {:?}\n",
            self.preprocessing.snapshot.binding
        );
        out.push_str("INFERENCE: Conditional coefficients do not establish group effectiveness or causal effects.\n");
        for t in &self.preprocessing.snapshot.terms {
            let expression = match t.expression {
                TermExpression::Main(j) => format!(
                    "{} [{}]",
                    self.preprocessing.snapshot.features[j].name,
                    self.preprocessing.snapshot.features[j].group
                ),
                TermExpression::Product(a, b) => format!(
                    "z({})*z({})",
                    self.preprocessing.snapshot.features[a].name,
                    self.preprocessing.snapshot.features[b].name
                ),
            };
            out.push_str(&format!(
                "{}: {} {:?} mean={:?} scale={:?} observed_bases={} observed_rows={}\n",
                t.name,
                expression,
                t.disposition,
                t.mean,
                t.scale,
                t.observed_bases,
                t.observed_rows
            ));
        }
        out.push_str(&self.model.coefficient_report()?);
        Ok(out)
    }

    /// PROPOSED: Canonical bounded-import ASCII artifact. Every finite float,
    /// including preprocessing and fit reports, uses exact IEEE-754 bits.
    pub fn to_text(&self) -> String {
        let s = &self.preprocessing.snapshot;
        let b = &s.binding;
        let r = &self.report;
        let bits = |x: f64| format!("{:016x}", x.to_bits());
        let optional = |x: Option<f64>| x.map(&bits).unwrap_or_else(|| "-".into());
        let mut text = format!(
            "SRE_PREPARED_V1\nbinding\t{}\t{}\t{}\t{}\t{}\t{}\ntraining\t{}\t{}\nfeatures\t{}\n",
            b.protocol,
            b.protocol_sha256,
            b.registry_sha256,
            b.manifest_sha256,
            b.source_sha256,
            b.fold,
            s.training_rows,
            s.training_bases,
            s.features.len()
        );
        for f in &s.features {
            let kind = match f.kind {
                FeatureKind::Required => "required",
                FeatureKind::Optional => "optional",
                FeatureKind::MissingIndicator => "indicator",
            };
            text.push_str(&format!("feature\t{}\t{}\t{}\n", f.name, f.group, kind));
        }
        text.push_str(&format!("terms\t{}\n", s.terms.len()));
        for t in &s.terms {
            let (kind, a, b) = match t.expression {
                TermExpression::Main(j) => ("main", j.to_string(), "-".into()),
                TermExpression::Product(a, b) => ("product", a.to_string(), b.to_string()),
            };
            let status = match t.disposition {
                DropReason::Retained => "retained",
                DropReason::AllMissing => "all_missing",
                DropReason::Constant => "constant",
                DropReason::ParentDropped => "parent_dropped",
            };
            text.push_str(&format!(
                "term\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                t.name,
                kind,
                a,
                b,
                status,
                t.observed_bases,
                t.observed_rows,
                optional(t.mean),
                optional(t.scale)
            ));
        }
        text.push_str(&format!(
            "report\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\nmodel\n",
            r.training_rows,
            r.excluded_unknown_rows,
            r.training_bases_with_known_rows,
            r.positive_rows,
            r.negative_rows,
            r.iterations,
            if r.converged { "1" } else { "0" },
            bits(r.initial_objective),
            bits(r.final_objective),
            bits(r.maximum_absolute_gradient),
            bits(r.step_size)
        ));
        text.push_str(&self.model.to_text());
        text
    }

    /// PROPOSED: Limits apply before count-controlled decoding/allocation;
    /// import also binds protocol, registry, manifest, source and fold identity.
    /// The text and reports are ordinary data, not a training/custody proof.
    pub fn from_text(
        text: &str,
        expected: &TransformBinding,
        limits: ImportLimits,
    ) -> Result<Self, ModelError> {
        fn error() -> ModelError {
            ModelError::InvalidModel("prepared artifact encoding".into())
        }
        fn parts<'a>(
            line: Option<&'a str>,
            tag: &str,
            n: usize,
        ) -> Result<Vec<&'a str>, ModelError> {
            let v = line.ok_or_else(error)?.split('\t').collect::<Vec<_>>();
            if v.len() != n || v[0] != tag {
                return Err(error());
            }
            Ok(v)
        }
        fn number(x: &str) -> Result<usize, ModelError> {
            x.parse().map_err(|_| error())
        }
        fn float(x: &str) -> Result<f64, ModelError> {
            if x.len() != 16
                || !x
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(error());
            }
            let value = f64::from_bits(u64::from_str_radix(x, 16).map_err(|_| error())?);
            if !value.is_finite() {
                return Err(error());
            }
            Ok(value)
        }
        fn optional(x: &str) -> Result<Option<f64>, ModelError> {
            if x == "-" {
                Ok(None)
            } else {
                float(x).map(Some)
            }
        }
        if text.len() > limits.max_bytes
            || !text.is_ascii()
            || text.contains('\r')
            || !text.ends_with('\n')
        {
            return Err(error());
        }
        let (header, model_text) = text.split_once("\nmodel\n").ok_or_else(error)?;
        let mut lines = header.lines();
        if lines.next() != Some("SRE_PREPARED_V1") {
            return Err(error());
        }
        let b = parts(lines.next(), "binding", 7)?;
        let binding = TransformBinding {
            protocol: b[1].into(),
            protocol_sha256: b[2].into(),
            registry_sha256: b[3].into(),
            manifest_sha256: b[4].into(),
            source_sha256: b[5].into(),
            fold: b[6].into(),
        };
        let counts = parts(lines.next(), "training", 3)?;
        let training_rows = number(counts[1])?;
        let training_bases = number(counts[2])?;
        let count = number(parts(lines.next(), "features", 2)?[1])?;
        if count == 0 || count > limits.max_terms {
            return Err(error());
        }
        let mut features = Vec::new();
        for _ in 0..count {
            let v = parts(lines.next(), "feature", 4)?;
            let kind = match v[3] {
                "required" => FeatureKind::Required,
                "optional" => FeatureKind::Optional,
                "indicator" => FeatureKind::MissingIndicator,
                _ => return Err(error()),
            };
            features.push(FeatureColumn {
                name: v[1].into(),
                group: v[2].into(),
                kind,
            });
        }
        let count = number(parts(lines.next(), "terms", 2)?[1])?;
        if count < features.len() || count > limits.max_terms {
            return Err(error());
        }
        let mut terms = Vec::new();
        for _ in 0..count {
            let v = parts(lines.next(), "term", 10)?;
            let expression = match v[2] {
                "main" if v[4] == "-" => TermExpression::Main(number(v[3])?),
                "product" => TermExpression::Product(number(v[3])?, number(v[4])?),
                _ => return Err(error()),
            };
            let disposition = match v[5] {
                "retained" => DropReason::Retained,
                "all_missing" => DropReason::AllMissing,
                "constant" => DropReason::Constant,
                "parent_dropped" => DropReason::ParentDropped,
                _ => return Err(error()),
            };
            terms.push(TermMoments {
                name: v[1].into(),
                expression,
                mean: optional(v[8])?,
                scale: optional(v[9])?,
                observed_bases: number(v[6])?,
                observed_rows: number(v[7])?,
                disposition,
            });
        }
        let v = parts(lines.next(), "report", 12)?;
        let report = FitReport {
            training_rows: number(v[1])?,
            excluded_unknown_rows: number(v[2])?,
            training_bases_with_known_rows: number(v[3])?,
            positive_rows: number(v[4])?,
            negative_rows: number(v[5])?,
            iterations: number(v[6])?,
            converged: match v[7] {
                "1" => true,
                "0" => false,
                _ => return Err(error()),
            },
            initial_objective: float(v[8])?,
            final_objective: float(v[9])?,
            maximum_absolute_gradient: float(v[10])?,
            step_size: float(v[11])?,
        };
        if lines.next().is_some() {
            return Err(error());
        }
        let snapshot = PreprocessingSnapshot {
            version: 1,
            binding,
            features,
            terms,
            training_rows,
            training_bases,
        };
        let model = Self::from_artifact(
            PreparedArtifact {
                preprocessing: snapshot,
                model_text: model_text.into(),
                report,
            },
            expected,
            limits,
        )?;
        if model.to_text() != text {
            return Err(error());
        }
        Ok(model)
    }
}
