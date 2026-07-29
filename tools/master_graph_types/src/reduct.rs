//! Derived child-model to parent-model reducts.
//!
//! A reduct is not a declaration. It is a canonical projection through a
//! parent-to-child inclusion and may resolve to an existing named model only
//! after full canonical projected bytes compare equal.
//! The MG4 inventory maps this derived view to the authoritative theory
//! variance and model-evidence requirement markers.

use crate::canonical::{
    CanonicalDomain, CanonicalWriter, Sha256V1, StableDigest, StableDigestAlgorithm,
    StableNormalizationContractId,
};
use crate::evidence::CertifiedModelBundle;
use crate::extension::TheoryMorphism;
use crate::identity::{IdentityLimits, StableDeclarationKey};
use crate::model::AlgebraicModelId;
use crate::theory::{AlgebraicTheoryBundle, LawId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableModelReductIdentity(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableModelReductContentFingerprint(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableProjectedSortInterpretation {
    pub sort: StableDeclarationKey,
    pub value_space: StableDeclarationKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableProjectedOperationInterpretation {
    pub operation: StableDeclarationKey,
    pub morphism: StableDeclarationKey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableProjectedLawEvidence {
    pub law: StableDeclarationKey,
    pub instantiated_proposition: crate::model::StableInstantiatedPropositionKey,
    pub evidence: StableDeclarationKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectedParentInterpretation {
    pub parent_theory: StableDeclarationKey,
    pub sort_interpretations: Box<[StableProjectedSortInterpretation]>,
    pub operation_interpretations: Box<[StableProjectedOperationInterpretation]>,
    pub law_evidence: Box<[StableProjectedLawEvidence]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelReduct {
    pub child_model: StableDeclarationKey,
    pub inclusion: StableDeclarationKey,
    pub parent_theory: StableDeclarationKey,
    pub projected: ProjectedParentInterpretation,
    pub content_fingerprint: StableModelReductContentFingerprint,
    pub identity: StableModelReductIdentity,
    pub canonical_projected_bytes: Box<[u8]>,
    pub resolved_existing_model: Option<AlgebraicModelId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct InheritedLawEvidenceBinding {
    pub inherited_law: LawId,
    pub evidence: crate::model::EvidenceId,
    pub source_parent_model: AlgebraicModelId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelReductError {
    Encoding(Box<str>),
    WrongParentTheory,
    IncompleteSortProjection,
    IncompleteOperationProjection,
    IncompleteLawProjection,
    DuplicateSortProjection(StableDeclarationKey),
    DuplicateOperationProjection(StableDeclarationKey),
    DuplicateLawProjection(StableDeclarationKey),
    ForeignSortProjection(StableDeclarationKey),
    ForeignOperationProjection(StableDeclarationKey),
    ForeignLawProjection(StableDeclarationKey),
    EvidenceForDifferentLaw,
    EvidenceForDifferentModel,
    InstantiatedPropositionMismatch,
    StableHashCollision,
    MultipleExactParentModelMatches,
    MissingProjectedTarget(StableDeclarationKey),
}

impl fmt::Display for ModelReductError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ModelReductError {}
impl From<crate::canonical::CanonicalEncodingError> for ModelReductError {
    fn from(value: crate::canonical::CanonicalEncodingError) -> Self {
        Self::Encoding(format!("{value:?}").into())
    }
}

pub fn derive_model_reduct(
    child_model: StableDeclarationKey,
    inclusion: &TheoryMorphism,
    parent: &AlgebraicTheoryBundle,
    child_effective: &ProjectedParentInterpretation,
    existing_models: &[CertifiedModelBundle],
    limits: IdentityLimits,
) -> Result<ModelReduct, ModelReductError> {
    if child_effective.parent_theory != parent.theory.declaration_key
        || inclusion.source != parent.theory.id
    {
        return Err(ModelReductError::WrongParentTheory);
    }
    let mut projected = child_effective.clone();
    canonicalize_and_validate_projection(&mut projected, parent)?;
    let canonical_projected_bytes = encode_projected(&projected, limits)?.into_boxed_slice();
    let content = StableModelReductContentFingerprint(Sha256V1.digest(&canonical_projected_bytes));
    let mut identity_writer = CanonicalWriter::semantic(
        CanonicalDomain::ModelReduct,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    identity_writer.write_digest(child_model.0)?;
    identity_writer.write_digest(inclusion.declaration_key.0)?;
    identity_writer.write_digest(parent.theory.declaration_key.0)?;
    identity_writer.write_bytes(&canonical_projected_bytes)?;
    let identity = StableModelReductIdentity(Sha256V1.digest(identity_writer.as_bytes()));
    let mut exact_matches = Vec::new();
    for bundle in existing_models
        .iter()
        .filter(|b| b.core.model.theory == parent.theory.id)
    {
        let existing = project_existing(bundle, parent)?;
        let bytes = encode_projected(&existing, limits)?;
        let digest = Sha256V1.digest(&bytes);
        if digest == content.0 {
            if bytes != canonical_projected_bytes.as_ref() {
                return Err(ModelReductError::StableHashCollision);
            }
            exact_matches.push(bundle.core.model.id);
        }
    }
    if exact_matches.len() > 1 {
        return Err(ModelReductError::MultipleExactParentModelMatches);
    }
    Ok(ModelReduct {
        child_model,
        inclusion: inclusion.declaration_key,
        parent_theory: parent.theory.declaration_key,
        projected,
        content_fingerprint: content,
        identity,
        canonical_projected_bytes,
        resolved_existing_model: exact_matches.into_iter().next(),
    })
}

fn canonicalize_and_validate_projection(
    p: &mut ProjectedParentInterpretation,
    parent: &AlgebraicTheoryBundle,
) -> Result<(), ModelReductError> {
    p.sort_interpretations.sort_unstable_by_key(|v| v.sort);
    p.operation_interpretations
        .sort_unstable_by_key(|v| v.operation);
    p.law_evidence.sort_unstable_by_key(|v| v.law);
    validate_keys(
        p.sort_interpretations.iter().map(|v| v.sort),
        parent.sorts.iter().map(|v| v.declaration_key),
        |k| ModelReductError::DuplicateSortProjection(k),
        |k| ModelReductError::ForeignSortProjection(k),
        ModelReductError::IncompleteSortProjection,
    )?;
    validate_keys(
        p.operation_interpretations.iter().map(|v| v.operation),
        parent.operations.iter().map(|v| v.declaration_key),
        |k| ModelReductError::DuplicateOperationProjection(k),
        |k| ModelReductError::ForeignOperationProjection(k),
        ModelReductError::IncompleteOperationProjection,
    )?;
    validate_keys(
        p.law_evidence.iter().map(|v| v.law),
        parent.laws.iter().map(|v| v.declaration_key),
        |k| ModelReductError::DuplicateLawProjection(k),
        |k| ModelReductError::ForeignLawProjection(k),
        ModelReductError::IncompleteLawProjection,
    )
}

fn validate_keys(
    actual: impl Iterator<Item = StableDeclarationKey>,
    expected: impl Iterator<Item = StableDeclarationKey>,
    dup: impl Fn(StableDeclarationKey) -> ModelReductError,
    foreign: impl Fn(StableDeclarationKey) -> ModelReductError,
    incomplete: ModelReductError,
) -> Result<(), ModelReductError> {
    let expected: BTreeSet<_> = expected.collect();
    let mut seen = BTreeSet::new();
    for key in actual {
        if !seen.insert(key) {
            return Err(dup(key));
        }
        if !expected.contains(&key) {
            return Err(foreign(key));
        }
    }
    if seen != expected {
        return Err(incomplete);
    }
    Ok(())
}

fn project_existing(
    bundle: &CertifiedModelBundle,
    parent: &AlgebraicTheoryBundle,
) -> Result<ProjectedParentInterpretation, ModelReductError> {
    let sorts: BTreeMap<_, _> = parent
        .sorts
        .iter()
        .map(|v| (v.id, v.declaration_key))
        .collect();
    let operations: BTreeMap<_, _> = parent
        .operations
        .iter()
        .map(|v| (v.id, v.declaration_key))
        .collect();
    let laws: BTreeMap<_, _> = parent
        .laws
        .iter()
        .map(|v| (v.id, v.declaration_key))
        .collect();
    let values: BTreeMap<_, _> = bundle
        .core
        .value_spaces
        .iter()
        .map(|v| (v.id, v.declaration_key))
        .collect();
    let morphisms: BTreeMap<_, _> = bundle
        .core
        .morphisms
        .iter()
        .map(|v| (v.id, v.declaration_key))
        .collect();
    let evidence: BTreeMap<_, _> = bundle.evidence.iter().map(|v| (v.id, v)).collect();
    let mut p =
        ProjectedParentInterpretation {
            parent_theory: parent.theory.declaration_key,
            sort_interpretations: bundle
                .core
                .model
                .sort_interpretations
                .iter()
                .map(|v| {
                    Ok(StableProjectedSortInterpretation {
                        sort: *sorts.get(&v.sort).ok_or(
                            ModelReductError::MissingProjectedTarget(parent.theory.declaration_key),
                        )?,
                        value_space: *values.get(&v.value_space).ok_or(
                            ModelReductError::MissingProjectedTarget(parent.theory.declaration_key),
                        )?,
                    })
                })
                .collect::<Result<_, ModelReductError>>()?,
            operation_interpretations: bundle
                .core
                .model
                .operation_interpretations
                .iter()
                .map(|v| {
                    Ok(StableProjectedOperationInterpretation {
                        operation: *operations.get(&v.operation).ok_or(
                            ModelReductError::MissingProjectedTarget(parent.theory.declaration_key),
                        )?,
                        morphism: *morphisms.get(&v.morphism).ok_or(
                            ModelReductError::MissingProjectedTarget(parent.theory.declaration_key),
                        )?,
                    })
                })
                .collect::<Result<_, ModelReductError>>()?,
            law_evidence: bundle
                .core
                .model
                .law_evidence
                .iter()
                .map(|binding| {
                    let e = *evidence
                        .get(&binding.evidence)
                        .ok_or(ModelReductError::EvidenceForDifferentModel)?;
                    if e.law != binding.law {
                        return Err(ModelReductError::EvidenceForDifferentLaw);
                    }
                    if e.model != bundle.core.model.id {
                        return Err(ModelReductError::EvidenceForDifferentModel);
                    }
                    Ok(StableProjectedLawEvidence {
                        law: *laws
                            .get(&binding.law)
                            .ok_or(ModelReductError::EvidenceForDifferentLaw)?,
                        instantiated_proposition: e.instantiated_proposition,
                        evidence: e.declaration_key,
                    })
                })
                .collect::<Result<_, ModelReductError>>()?,
        };
    canonicalize_and_validate_projection(&mut p, parent)?;
    Ok(p)
}

fn encode_projected(
    p: &ProjectedParentInterpretation,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ModelReductError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::ModelReduct,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(p.parent_theory.0)?;
    w.write_len(p.sort_interpretations.len())?;
    for v in &p.sort_interpretations {
        w.write_digest(v.sort.0)?;
        w.write_digest(v.value_space.0)?;
    }
    w.write_len(p.operation_interpretations.len())?;
    for v in &p.operation_interpretations {
        w.write_digest(v.operation.0)?;
        w.write_digest(v.morphism.0)?;
    }
    w.write_len(p.law_evidence.len())?;
    for v in &p.law_evidence {
        w.write_digest(v.law.0)?;
        w.write_digest(v.instantiated_proposition.0)?;
        w.write_digest(v.evidence.0)?;
    }
    Ok(w.into_bytes())
}

pub fn projection_from_existing_parent_model(
    bundle: &CertifiedModelBundle,
    parent: &AlgebraicTheoryBundle,
) -> Result<ProjectedParentInterpretation, ModelReductError> {
    project_existing(bundle, parent)
}

pub fn validate_inherited_law_evidence(
    binding: InheritedLawEvidenceBinding,
    parent_model: &CertifiedModelBundle,
    parent: &AlgebraicTheoryBundle,
) -> Result<(), ModelReductError> {
    if binding.source_parent_model != parent_model.core.model.id {
        return Err(ModelReductError::EvidenceForDifferentModel);
    }
    let law = parent
        .laws
        .iter()
        .find(|law| law.id == binding.inherited_law)
        .ok_or(ModelReductError::EvidenceForDifferentLaw)?;
    let evidence = parent_model
        .evidence
        .iter()
        .find(|e| e.id == binding.evidence)
        .ok_or(ModelReductError::EvidenceForDifferentModel)?;
    if evidence.model != parent_model.core.model.id {
        return Err(ModelReductError::EvidenceForDifferentModel);
    }
    if evidence.law != law.id || evidence.proposition != law.proposition {
        return Err(ModelReductError::EvidenceForDifferentLaw);
    }
    let instantiated = parent_model
        .core
        .instantiated_propositions
        .iter()
        .find(|p| p.stable_key == evidence.instantiated_proposition)
        .ok_or(ModelReductError::InstantiatedPropositionMismatch)?;
    if instantiated.theory_proposition != law.proposition
        || instantiated.model != parent_model.core.model.id
    {
        return Err(ModelReductError::InstantiatedPropositionMismatch);
    }
    match &evidence.verification {
        crate::evidence::EvidenceVerificationRecord::LoomCertificateChecked {
            assumptions, ..
        } if assumptions.is_empty() => Ok(()),
        _ => Err(ModelReductError::EvidenceForDifferentLaw),
    }
}
