//! PROPOSED: M-R1 fold-local variant schemas; no labels, optimizer or study run.
//! SOURCE: Numerical masks/moments/drop rules are delegated to the unchanged
//! G08-06 R1 FrozenPreprocessor. A FULL fit contributes only its retained count
//! to RAW_CAPACITY, never its column values or optional operands.
use super::registry::{COLUMNS, Group, INTERACTIONS};
use crate::loomlab::sre_model::preprocess::{
    DropReason, FeatureColumn, FeatureKind, FrozenPreprocessor, MaskedDataset, PrimaryBase,
    TermExpression, TermMoments, TransformBinding, TransformedRow,
};
use crate::loomlab::sre_model::{Interaction, ModelError};
use std::collections::BTreeSet;

pub const VERSION: &str = "sre-study-m-r1-variants-v1";
pub const RAW_PAIR_COUNT: usize = 42 * 43 / 2;
const MAX_TERMS: usize = 42 + RAW_PAIR_COUNT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Raw,
    Full,
    MinusProxy,
    MinusLandmark,
    MinusTree,
    MinusAlpha,
    PlusProxy,
    PlusLandmark,
    PlusTree,
    PlusAlpha,
    InteractionsOff,
    ReachedOff,
    StatusOnly,
    RawCapacity,
}
pub const VARIANTS: [Variant; 14] = [
    Variant::Raw,
    Variant::Full,
    Variant::MinusProxy,
    Variant::MinusLandmark,
    Variant::MinusTree,
    Variant::MinusAlpha,
    Variant::PlusProxy,
    Variant::PlusLandmark,
    Variant::PlusTree,
    Variant::PlusAlpha,
    Variant::InteractionsOff,
    Variant::ReachedOff,
    Variant::StatusOnly,
    Variant::RawCapacity,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionMode {
    Off,
    On,
}

impl Variant {
    pub fn id(self) -> &'static str {
        match self {
            Self::Raw => "RAW",
            Self::Full => "FULL",
            Self::MinusProxy => "MINUS_PROXY",
            Self::MinusLandmark => "MINUS_LANDMARK",
            Self::MinusTree => "MINUS_TREE",
            Self::MinusAlpha => "MINUS_ALPHA",
            Self::PlusProxy => "PLUS_PROXY",
            Self::PlusLandmark => "PLUS_LANDMARK",
            Self::PlusTree => "PLUS_TREE",
            Self::PlusAlpha => "PLUS_ALPHA",
            Self::InteractionsOff => "INTERACTIONS_OFF",
            Self::ReachedOff => "REACHED_OFF",
            Self::StatusOnly => "STATUS_ONLY",
            Self::RawCapacity => "RAW_CAPACITY",
        }
    }
    pub fn effective_mode(self, requested: InteractionMode) -> InteractionMode {
        if self == Self::InteractionsOff {
            InteractionMode::Off
        } else {
            requested
        }
    }
    fn contains(self, index: usize) -> bool {
        let group = COLUMNS[index].group;
        let raw = matches!(group, Group::Raw | Group::Reached);
        match self {
            Self::Raw | Self::RawCapacity => raw,
            Self::Full | Self::InteractionsOff => true,
            Self::MinusProxy => group != Group::Proxy,
            Self::MinusLandmark => group != Group::Landmark,
            Self::MinusTree => group != Group::Tree,
            Self::MinusAlpha => group != Group::Alpha,
            Self::PlusProxy => raw || group == Group::Proxy,
            Self::PlusLandmark => raw || group == Group::Landmark,
            Self::PlusTree => raw || group == Group::Tree,
            Self::PlusAlpha => raw || group == Group::Alpha,
            Self::ReachedOff => group != Group::Reached,
            Self::StatusOnly => raw || index >= 60,
        }
    }
}

/// PROPOSED: Stable registry positions, before any training-dependent drops.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantSchema {
    columns: Vec<usize>,
    named_products: Vec<usize>,
}
impl VariantSchema {
    pub fn new(variant: Variant, mode: InteractionMode) -> Self {
        let columns = (0..COLUMNS.len())
            .filter(|&i| variant.contains(i))
            .collect::<Vec<_>>();
        let named_products = if variant.effective_mode(mode) == InteractionMode::On {
            INTERACTIONS
                .iter()
                .enumerate()
                .filter(|(_, t)| columns.contains(&t.left) && columns.contains(&t.right))
                .map(|(i, _)| i)
                .collect()
        } else {
            Vec::new()
        };
        Self {
            columns,
            named_products,
        }
    }
    pub fn columns(&self) -> &[usize] {
        &self.columns
    }
    pub fn named_products(&self) -> &[usize] {
        &self.named_products
    }
    fn interactions(&self) -> Vec<Interaction> {
        self.named_products
            .iter()
            .map(|&i| {
                let t = INTERACTIONS[i];
                Interaction {
                    name: format!("named_{i:02}"),
                    left: COLUMNS[t.left].id.into(),
                    right: COLUMNS[t.right].id.into(),
                }
            })
            .collect()
    }
}

/// SOURCE: Exact registry identity, including the four observed indicators.
pub fn feature_columns() -> Vec<FeatureColumn> {
    COLUMNS
        .iter()
        .map(|c| FeatureColumn {
            name: c.id.into(),
            group: match c.group {
                Group::Raw => "RAW",
                Group::Reached => "REACHED",
                Group::Proxy => "PROXY",
                Group::Landmark => "LANDMARK",
                Group::Tree => "TREE",
                Group::Alpha => "ALPHA",
            }
            .into(),
            kind: if c.index < 42 {
                FeatureKind::Required
            } else if c.index < 60 {
                FeatureKind::Optional
            } else {
                FeatureKind::MissingIndicator
            },
        })
        .collect()
}
fn registry_input(data: &MaskedDataset) -> Result<(), ModelError> {
    if data.features() != feature_columns() {
        return Err(ModelError::InvalidData(
            "G08-07 frozen registry order/kinds".into(),
        ));
    }
    Ok(())
}
fn project(data: &MaskedDataset, columns: &[usize]) -> Result<MaskedDataset, ModelError> {
    let features = columns
        .iter()
        .map(|&i| data.features()[i].clone())
        .collect();
    let mut values = Vec::new();
    for i in 0..data.rows().len() {
        let row = data.row_values(i).unwrap();
        values.extend(columns.iter().map(|&j| row[j]));
    }
    MaskedDataset::new(features, data.rows().to_vec(), values)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapacityFailure {
    StartingCountExceedsTarget,
    CandidatesExhausted,
}
#[derive(Clone, Debug, PartialEq)]
pub enum VariantError {
    Input(ModelError),
    CapacityUnavailable {
        reason: CapacityFailure,
        target: usize,
        retained: usize,
    },
}
impl From<ModelError> for VariantError {
    fn from(error: ModelError) -> Self {
        Self::Input(error)
    }
}

/// PROPOSED: Count-only FULL derivation, tied to this call's binding/mode/lambda.
/// A dropped pair remains in the preprocessing snapshot for audit. Enumeration
/// stops immediately when the retained nonintercept count equals the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityAudit {
    pub full_retained_target: usize,
    pub starting_retained: usize,
    pub additional_pairs_examined: usize,
    pub additional_pairs_retained: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FrozenVariant {
    variant: Variant,
    requested_mode: InteractionMode,
    lambda: f64,
    schema: VariantSchema,
    preprocessing: FrozenPreprocessor,
    capacity: Option<CapacityAudit>,
}
impl FrozenVariant {
    pub fn variant(&self) -> Variant {
        self.variant
    }
    pub fn requested_mode(&self) -> InteractionMode {
        self.requested_mode
    }
    pub fn lambda(&self) -> f64 {
        self.lambda
    }
    pub fn schema(&self) -> &VariantSchema {
        &self.schema
    }
    pub fn preprocessing(&self) -> &FrozenPreprocessor {
        &self.preprocessing
    }
    pub fn capacity(&self) -> Option<&CapacityAudit> {
        self.capacity.as_ref()
    }
    pub fn projected_dataset(&self, data: &MaskedDataset) -> Result<MaskedDataset, ModelError> {
        registry_input(data)?;
        project(data, &self.schema.columns)
    }
    /// PROPOSED: Supports the later prepared-fit caller without inventing a
    /// second numerical convention. Refit only on the same admitted partition.
    pub fn interactions(&self) -> Vec<Interaction> {
        let s = self.preprocessing.snapshot();
        s.terms
            .iter()
            .filter_map(|t| match t.expression {
                TermExpression::Product(a, b) => Some(Interaction {
                    name: t.name.clone(),
                    left: s.features[a].name.clone(),
                    right: s.features[b].name.clone(),
                }),
                _ => None,
            })
            .collect()
    }
    pub fn transform_row(
        &self,
        data: &MaskedDataset,
        row: usize,
    ) -> Result<TransformedRow, ModelError> {
        registry_input(data)?;
        let raw = data
            .row_values(row)
            .ok_or_else(|| ModelError::InvalidData("row index".into()))?;
        let projected = self
            .schema
            .columns
            .iter()
            .map(|&i| raw[i])
            .collect::<Vec<_>>();
        let features = self
            .schema
            .columns
            .iter()
            .map(|&i| data.features()[i].clone())
            .collect::<Vec<_>>();
        self.preprocessing.transform_row(&features, &projected)
    }
}

pub(super) fn fit_schema(
    data: &MaskedDataset,
    manifest: &[PrimaryBase],
    schema: &VariantSchema,
    binding: TransformBinding,
) -> Result<(MaskedDataset, FrozenPreprocessor), ModelError> {
    let data = project(data, &schema.columns)?;
    let fitted =
        FrozenPreprocessor::fit(&data, manifest, &schema.interactions(), binding, MAX_TERMS)?;
    Ok((data, fitted))
}
pub(super) fn ordered_pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.into(), b.into())
    } else {
        (b.into(), a.into())
    }
}

pub(super) fn fill_capacity(
    data: &MaskedDataset,
    manifest: &[PrimaryBase],
    fitted: FrozenPreprocessor,
    target: usize,
    binding: &TransformBinding,
) -> Result<(FrozenPreprocessor, CapacityAudit), VariantError> {
    let mut snapshot = fitted.snapshot();
    let starting = fitted.columns().len();
    if starting > target {
        return Err(VariantError::CapacityUnavailable {
            reason: CapacityFailure::StartingCountExceedsTarget,
            target,
            retained: starting,
        });
    }
    let mut audit = CapacityAudit {
        full_retained_target: target,
        starting_retained: starting,
        additional_pairs_examined: 0,
        additional_pairs_retained: 0,
    };
    if starting == target {
        return Ok((fitted, audit));
    }
    let n = snapshot.features.len();
    let mut seen = snapshot
        .terms
        .iter()
        .filter_map(|t| match t.expression {
            TermExpression::Product(a, b) => Some(ordered_pair(
                &snapshot.features[a].name,
                &snapshot.features[b].name,
            )),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut parents = (0..n).collect::<Vec<_>>();
    parents.sort_by(|&a, &b| snapshot.features[a].name.cmp(&snapshot.features[b].name));
    let mut retained = starting;
    for (pos, &a) in parents.iter().enumerate() {
        for &b in &parents[pos..] {
            let pair = ordered_pair(&snapshot.features[a].name, &snapshot.features[b].name);
            if !seen.insert(pair.clone()) {
                continue;
            }
            audit.additional_pairs_examined += 1;
            let name = format!("raw_pair_{}__{}", pair.0, pair.1);
            let mut term = if snapshot.terms[a].disposition != DropReason::Retained
                || snapshot.terms[b].disposition != DropReason::Retained
            {
                TermMoments {
                    name,
                    expression: TermExpression::Product(a, b),
                    mean: None,
                    scale: None,
                    observed_bases: 0,
                    observed_rows: 0,
                    disposition: DropReason::ParentDropped,
                }
            } else {
                // SOURCE: Only the one/two RAW/REACHED operands enter this
                // trial. Identical row order/masks yield the exact same parent
                // moments as the initial fit. Q computes product-specific
                // observed weights, moments, imputation and drop disposition.
                let indices = if a == b { vec![a] } else { vec![a, b] };
                let trial = project(data, &indices)?;
                let product = Interaction {
                    name,
                    left: snapshot.features[a].name.clone(),
                    right: snapshot.features[b].name.clone(),
                };
                let result = FrozenPreprocessor::fit(
                    &trial,
                    manifest,
                    &[product],
                    binding.clone(),
                    MAX_TERMS,
                )?;
                let trial_snapshot = result.snapshot();
                for (local, &original) in indices.iter().enumerate() {
                    let old = &snapshot.terms[original];
                    let new = &trial_snapshot.terms[local];
                    if old.mean != new.mean
                        || old.scale != new.scale
                        || old.disposition != new.disposition
                        || old.observed_bases != new.observed_bases
                        || old.observed_rows != new.observed_rows
                    {
                        return Err(ModelError::InvalidModel(
                            "capacity parent moment disagreement".into(),
                        )
                        .into());
                    }
                }
                trial_snapshot.terms.last().unwrap().clone()
            };
            term.expression = TermExpression::Product(a, b);
            if term.disposition == DropReason::Retained {
                retained += 1;
                audit.additional_pairs_retained += 1;
            }
            snapshot.terms.push(term);
            if retained == target {
                let result = FrozenPreprocessor::from_snapshot(snapshot, MAX_TERMS)?;
                return Ok((result, audit));
            }
        }
    }
    Err(VariantError::CapacityUnavailable {
        reason: CapacityFailure::CandidatesExhausted,
        target,
        retained,
    })
}

/// PROPOSED: One fold/refit schema. No labels or evaluation partitions are
/// accepted. The caller binds the actual primary training manifest and must
/// supervise the complete attempt under the later G10 worker/time/account gate.
/// Q's public preprocessing API is cooperative/unbounded; this is no hard cap.
pub fn build(
    data: &MaskedDataset,
    manifest: &[PrimaryBase],
    variant: Variant,
    mode: InteractionMode,
    lambda: f64,
    binding: TransformBinding,
) -> Result<FrozenVariant, VariantError> {
    registry_input(data)?;
    if ![0.001, 0.01, 0.1, 1.0].contains(&lambda) {
        return Err(ModelError::InvalidConfiguration("registered lambda grid".into()).into());
    }
    let schema = VariantSchema::new(variant, mode);
    // SOURCE: FULL values and snapshot are dropped at this block boundary.
    // Only an integer count crosses into the RAW/REACHED capacity builder.
    let target = if variant == Variant::RawCapacity {
        let (_, full) = fit_schema(
            data,
            manifest,
            &VariantSchema::new(Variant::Full, mode),
            binding.clone(),
        )?;
        Some(full.columns().len())
    } else {
        None
    };
    let (projected, fitted) = fit_schema(data, manifest, &schema, binding.clone())?;
    let (preprocessing, capacity) = if let Some(target) = target {
        let (fit, audit) = fill_capacity(&projected, manifest, fitted, target, &binding)?;
        (fit, Some(audit))
    } else {
        (fitted, None)
    };
    Ok(FrozenVariant {
        variant,
        requested_mode: mode,
        lambda,
        schema,
        preprocessing,
        capacity,
    })
}
