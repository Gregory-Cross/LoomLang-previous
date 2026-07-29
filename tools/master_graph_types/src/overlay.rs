//! Immutable compiler-support and model-resolution overlays.
//!
//! Overlay roots are deliberately separate from `StableMasterGraphRoot`.
//! Traceability: impl:SEM-MODEL-RESOLUTION-001,
//! impl:SEM-RESOLUTION-POLICY-OVERLAY-001.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalReader, CanonicalWriter, Sha256V1,
    StableDigest, StableDigestAlgorithm, StableNormalizationContractId,
};
use crate::evidence::{EvidenceVerificationRecord, StableCheckerContractFingerprint};
use crate::identity::{
    IdentityLimits, StableDeclarationKey, StableMasterGraphRoot, StructuredName,
};
use crate::snapshot::MasterGraphSnapshot;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableResolutionOverlayRoot(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableSupportOverlayRoot(pub StableDigest);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CompilerSupportDisposition {
    Executable,
    SemanticOnly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompilerSupportRecord {
    pub model: StableDeclarationKey,
    pub disposition: CompilerSupportDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompilerSupportOverlay {
    pub snapshot_root: StableMasterGraphRoot,
    pub records: Box<[CompilerSupportRecord]>,
    pub root: StableSupportOverlayRoot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceAcceptancePolicy {
    pub checker_contract: StableCheckerContractFingerprint,
    pub environment: StableDigest,
    pub require_no_assumptions: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableSortResolution {
    pub theory_sort: StableDeclarationKey,
    pub concrete_value_space: StableDeclarationKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionPolicyRecord {
    pub scope: StructuredName,
    pub theory: StableDeclarationKey,
    pub concrete_sorts: Box<[StableSortResolution]>,
    pub canonical_models: Box<[StableDeclarationKey]>,
    pub evidence_policy: EvidenceAcceptancePolicy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionPolicyOverlay {
    pub snapshot_root: StableMasterGraphRoot,
    pub records: Box<[ResolutionPolicyRecord]>,
    pub root: StableResolutionOverlayRoot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolutionError {
    Encoding(CanonicalEncodingError),
    StaleOverlay {
        expected: StableMasterGraphRoot,
        actual: StableMasterGraphRoot,
    },
    MissingModel(StableDeclarationKey),
    NoCandidate,
    AmbiguousCandidates,
    WrongTheory,
    WrongConcreteCarrier,
    InsufficientEvidence,
    InvalidOrdering,
    RootMismatch,
    TrailingBytes,
}

impl fmt::Display for ResolutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ResolutionError {}

impl From<CanonicalEncodingError> for ResolutionError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}

impl CompilerSupportOverlay {
    pub fn new(
        snapshot: &MasterGraphSnapshot,
        mut records: Vec<CompilerSupportRecord>,
        limits: IdentityLimits,
    ) -> Result<Self, ResolutionError> {
        records.sort_unstable_by_key(|record| record.model);
        records.dedup();
        for record in &records {
            if snapshot.model_by_declaration_key(record.model).is_none() {
                return Err(ResolutionError::MissingModel(record.model));
            }
        }
        let root = support_root(snapshot.semantic_root, &records, limits)?;
        Ok(Self {
            snapshot_root: snapshot.semantic_root,
            records: records.into_boxed_slice(),
            root,
        })
    }

    pub fn to_canonical_bytes(&self, limits: IdentityLimits) -> Result<Box<[u8]>, ResolutionError> {
        let mut writer = CanonicalWriter::semantic(
            CanonicalDomain::SupportOverlay,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits.encoding,
        )?;
        writer.write_digest(self.snapshot_root.0)?;
        writer.write_digest(self.root.0)?;
        writer.write_len(self.records.len())?;
        for record in &self.records {
            writer.write_digest(record.model.0)?;
            writer.write_u16(match record.disposition {
                CompilerSupportDisposition::Executable => 1,
                CompilerSupportDisposition::SemanticOnly => 2,
            })?;
        }
        Ok(writer.into_bytes().into_boxed_slice())
    }

    pub fn from_canonical_bytes(
        bytes: &[u8],
        limits: IdentityLimits,
    ) -> Result<Self, ResolutionError> {
        let mut reader = CanonicalReader::semantic(
            bytes,
            CanonicalDomain::SupportOverlay,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits.encoding,
        )?;
        let snapshot_root = StableMasterGraphRoot(reader.read_digest()?);
        let root = StableSupportOverlayRoot(reader.read_digest()?);
        let count = reader.read_len()?;
        let mut records = Vec::with_capacity(count);
        for _ in 0..count {
            records.push(CompilerSupportRecord {
                model: StableDeclarationKey(reader.read_digest()?),
                disposition: match reader.read_u16()? {
                    1 => CompilerSupportDisposition::Executable,
                    2 => CompilerSupportDisposition::SemanticOnly,
                    _ => return Err(ResolutionError::InvalidOrdering),
                },
            });
        }
        if !reader.is_finished() {
            return Err(ResolutionError::TrailingBytes);
        }
        if support_root(snapshot_root, &records, limits)? != root {
            return Err(ResolutionError::RootMismatch);
        }
        Ok(Self {
            snapshot_root,
            records: records.into_boxed_slice(),
            root,
        })
    }
}

impl ResolutionPolicyOverlay {
    pub fn new(
        snapshot: &MasterGraphSnapshot,
        mut records: Vec<ResolutionPolicyRecord>,
        limits: IdentityLimits,
    ) -> Result<Self, ResolutionError> {
        for record in &mut records {
            record.concrete_sorts.sort_unstable();
            let mut canonical_models = record.canonical_models.to_vec();
            canonical_models.sort_unstable();
            canonical_models.dedup();
            record.canonical_models = canonical_models.into_boxed_slice();
            for model in &record.canonical_models {
                if snapshot.model_by_declaration_key(*model).is_none() {
                    return Err(ResolutionError::MissingModel(*model));
                }
            }
        }
        records.sort_unstable_by(|left, right| {
            (&left.scope, left.theory, &left.concrete_sorts).cmp(&(
                &right.scope,
                right.theory,
                &right.concrete_sorts,
            ))
        });
        let root = resolution_root(snapshot.semantic_root, &records, limits)?;
        Ok(Self {
            snapshot_root: snapshot.semantic_root,
            records: records.into_boxed_slice(),
            root,
        })
    }

    pub fn resolve_model_under_policy<'a>(
        &'a self,
        snapshot: &'a MasterGraphSnapshot,
        scope: &StructuredName,
        theory: StableDeclarationKey,
        concrete_sorts: &[StableSortResolution],
    ) -> Result<&'a crate::model::AlgebraicModel, ResolutionError> {
        if self.snapshot_root != snapshot.semantic_root {
            return Err(ResolutionError::StaleOverlay {
                expected: self.snapshot_root,
                actual: snapshot.semantic_root,
            });
        }
        let mut requested = concrete_sorts.to_vec();
        requested.sort_unstable();
        let record = self
            .records
            .iter()
            .find(|record| {
                record.scope == *scope
                    && record.theory == theory
                    && record.concrete_sorts.as_ref() == requested
            })
            .ok_or(ResolutionError::NoCandidate)?;
        let mut eligible = Vec::new();
        for key in &record.canonical_models {
            let model = snapshot
                .model_by_declaration_key(*key)
                .ok_or(ResolutionError::MissingModel(*key))?;
            let theory_record = snapshot
                .theory_bundles
                .iter()
                .find(|bundle| bundle.theory.id == model.theory)
                .ok_or(ResolutionError::WrongTheory)?;
            if theory_record.theory.declaration_key != theory {
                return Err(ResolutionError::WrongTheory);
            }
            let mut actual_sorts = model
                .sort_interpretations
                .iter()
                .map(|mapping| {
                    let sort = theory_record
                        .sorts
                        .iter()
                        .find(|sort| sort.id == mapping.sort)
                        .ok_or(ResolutionError::WrongConcreteCarrier)?;
                    let value = snapshot
                        .certified_model_bundles
                        .iter()
                        .flat_map(|bundle| bundle.core.value_spaces.iter())
                        .find(|value| value.id == mapping.value_space)
                        .ok_or(ResolutionError::WrongConcreteCarrier)?;
                    Ok(StableSortResolution {
                        theory_sort: sort.declaration_key,
                        concrete_value_space: value.declaration_key,
                    })
                })
                .collect::<Result<Vec<_>, ResolutionError>>()?;
            actual_sorts.sort_unstable();
            if actual_sorts != requested {
                return Err(ResolutionError::WrongConcreteCarrier);
            }
            if !model_evidence_is_accepted(snapshot, model.id, &record.evidence_policy) {
                return Err(ResolutionError::InsufficientEvidence);
            }
            eligible.push(model);
        }
        match eligible.as_slice() {
            [model] => Ok(*model),
            [] => Err(ResolutionError::NoCandidate),
            _ => Err(ResolutionError::AmbiguousCandidates),
        }
    }

    pub fn to_canonical_bytes(&self, limits: IdentityLimits) -> Result<Box<[u8]>, ResolutionError> {
        let mut writer = CanonicalWriter::semantic(
            CanonicalDomain::ResolutionOverlay,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits.encoding,
        )?;
        encode_resolution_overlay(self, &mut writer)?;
        Ok(writer.into_bytes().into_boxed_slice())
    }

    pub fn from_canonical_bytes(
        bytes: &[u8],
        limits: IdentityLimits,
    ) -> Result<Self, ResolutionError> {
        let mut reader = CanonicalReader::semantic(
            bytes,
            CanonicalDomain::ResolutionOverlay,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits.encoding,
        )?;
        let snapshot_root = StableMasterGraphRoot(reader.read_digest()?);
        let root = StableResolutionOverlayRoot(reader.read_digest()?);
        let count = reader.read_len()?;
        let mut records = Vec::with_capacity(count);
        for _ in 0..count {
            let scope = decode_name(&mut reader)?;
            let theory = StableDeclarationKey(reader.read_digest()?);
            let sort_count = reader.read_len()?;
            let mut concrete_sorts = Vec::with_capacity(sort_count);
            for _ in 0..sort_count {
                concrete_sorts.push(StableSortResolution {
                    theory_sort: StableDeclarationKey(reader.read_digest()?),
                    concrete_value_space: StableDeclarationKey(reader.read_digest()?),
                });
            }
            let model_count = reader.read_len()?;
            let mut canonical_models = Vec::with_capacity(model_count);
            for _ in 0..model_count {
                canonical_models.push(StableDeclarationKey(reader.read_digest()?));
            }
            records.push(ResolutionPolicyRecord {
                scope,
                theory,
                concrete_sorts: concrete_sorts.into_boxed_slice(),
                canonical_models: canonical_models.into_boxed_slice(),
                evidence_policy: EvidenceAcceptancePolicy {
                    checker_contract: StableCheckerContractFingerprint(reader.read_digest()?),
                    environment: reader.read_digest()?,
                    require_no_assumptions: match reader.read_u8()? {
                        0 => false,
                        1 => true,
                        _ => return Err(ResolutionError::InvalidOrdering),
                    },
                },
            });
        }
        if !reader.is_finished() {
            return Err(ResolutionError::TrailingBytes);
        }
        let expected = resolution_root(snapshot_root, &records, limits)?;
        if expected != root {
            return Err(ResolutionError::RootMismatch);
        }
        Ok(Self {
            snapshot_root,
            records: records.into_boxed_slice(),
            root,
        })
    }
}

fn model_evidence_is_accepted(
    snapshot: &MasterGraphSnapshot,
    model: crate::model::AlgebraicModelId,
    policy: &EvidenceAcceptancePolicy,
) -> bool {
    let Some(bundle) = snapshot
        .certified_model_bundles
        .iter()
        .find(|bundle| bundle.core.model.id == model)
    else {
        return false;
    };
    !bundle.evidence.is_empty()
        && bundle
            .evidence
            .iter()
            .all(|evidence| match &evidence.verification {
                EvidenceVerificationRecord::LoomCertificateChecked {
                    checker,
                    environment,
                    assumptions,
                    ..
                } => {
                    checker.contract_fingerprint == policy.checker_contract
                        && *environment == policy.environment
                        && (!policy.require_no_assumptions || assumptions.is_empty())
                }
                _ => false,
            })
}

fn support_root(
    snapshot: StableMasterGraphRoot,
    records: &[CompilerSupportRecord],
    limits: IdentityLimits,
) -> Result<StableSupportOverlayRoot, ResolutionError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::SupportOverlay,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(snapshot.0)?;
    writer.write_len(records.len())?;
    for record in records {
        writer.write_digest(record.model.0)?;
        writer.write_u16(match record.disposition {
            CompilerSupportDisposition::Executable => 1,
            CompilerSupportDisposition::SemanticOnly => 2,
        })?;
    }
    Ok(StableSupportOverlayRoot(Sha256V1.digest(writer.as_bytes())))
}

fn resolution_root(
    snapshot: StableMasterGraphRoot,
    records: &[ResolutionPolicyRecord],
    limits: IdentityLimits,
) -> Result<StableResolutionOverlayRoot, ResolutionError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::ResolutionOverlay,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(snapshot.0)?;
    writer.write_len(records.len())?;
    for record in records {
        encode_resolution_record(record, &mut writer)?;
    }
    Ok(StableResolutionOverlayRoot(
        Sha256V1.digest(writer.as_bytes()),
    ))
}

fn encode_resolution_overlay(
    overlay: &ResolutionPolicyOverlay,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_digest(overlay.snapshot_root.0)?;
    writer.write_digest(overlay.root.0)?;
    writer.write_len(overlay.records.len())?;
    for record in &overlay.records {
        encode_resolution_record(record, writer)?;
    }
    Ok(())
}

fn encode_resolution_record(
    record: &ResolutionPolicyRecord,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    encode_name(&record.scope, writer)?;
    writer.write_digest(record.theory.0)?;
    writer.write_len(record.concrete_sorts.len())?;
    for sort in &record.concrete_sorts {
        writer.write_digest(sort.theory_sort.0)?;
        writer.write_digest(sort.concrete_value_space.0)?;
    }
    writer.write_len(record.canonical_models.len())?;
    for model in &record.canonical_models {
        writer.write_digest(model.0)?;
    }
    writer.write_digest(record.evidence_policy.checker_contract.0)?;
    writer.write_digest(record.evidence_policy.environment)?;
    writer.write_bool(record.evidence_policy.require_no_assumptions)
}

fn encode_name(
    name: &StructuredName,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(name.segments.len())?;
    for segment in &name.segments {
        match segment {
            crate::identity::StructuredNameSegment::String(value) => {
                writer.write_u16(1)?;
                writer.write_str(value)?;
            }
            crate::identity::StructuredNameSegment::Numeric(value) => {
                writer.write_u16(2)?;
                writer.write_u64(*value)?;
            }
        }
    }
    Ok(())
}

fn decode_name(reader: &mut CanonicalReader<'_>) -> Result<StructuredName, ResolutionError> {
    let count = reader.read_len()?;
    let mut segments = Vec::with_capacity(count);
    for _ in 0..count {
        segments.push(match reader.read_u16()? {
            1 => crate::identity::StructuredNameSegment::String(reader.read_string()?),
            2 => crate::identity::StructuredNameSegment::Numeric(reader.read_u64()?),
            _ => return Err(ResolutionError::InvalidOrdering),
        });
    }
    Ok(StructuredName::new(segments))
}
