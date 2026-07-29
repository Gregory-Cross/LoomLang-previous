//! Immutable MasterGraph snapshots and independently reconstructed indexes.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalReader, CanonicalWriter, Sha256V1,
    StableDigest, StableDigestAlgorithm, StableNormalizationContractId,
};
use crate::evidence::{CertifiedModelBundle, ModelTypedSemanticEdges, StagedCertifiedModelBundle};
use crate::evidence_validation::{
    EvidenceValidationError, build_certified_model_bundles, decode_model_artifact,
    decode_model_edges, encode_model_artifact, encode_model_edges, reconstruct_model_edges,
    staged_from_certified_bundle, validate_model_storage,
};
use crate::extension::{ExtensionTypedSemanticEdges, StagedTheoryExtension, TheoryExtensionBundle};
use crate::extension_validation::{
    ExtensionValidationError, build_extension_bundles, decode_extension_artifact,
    decode_extension_edges, encode_extension_artifact, encode_extension_edges,
    extension_semantic_bytes, reconstruct_extension_edges, staged_from_extension_bundle,
    validate_extension_storage,
};
use crate::identity::{
    DeclarationId, DeclarationIdentityInput, IdentityLimits, NormalizedDeclarationGroup,
    SemanticContent, StableDeclarationGroupKey, StableDeclarationKey, StableIdentityError,
    StableMasterGraphRoot, StableSemanticContentFingerprint, StableSnapshotByteHash,
    content_fingerprint_with, declaration_group_key_with, declaration_group_member_key_with,
    declaration_key_with,
};
use crate::model::{AlgebraicModel, Morphism, ValueSpace};
use crate::monoid::{
    BoolAndMonoidBundle, MonoidModelTypedSemanticEdges, StagedBoolAndMonoidBundle,
};
use crate::monoid_validation::{
    BoolMonoidValidationError, build_bool_monoid_bundles, decode_bool_monoid_artifact,
    decode_monoid_edges, encode_bool_monoid_artifact, encode_monoid_edges,
    reconstruct_monoid_model_edges, validate_bool_monoid_storage,
};
use crate::theory::{
    AlgebraicTheory, AlgebraicTheoryBundle, AlgebraicTheoryId, Law, OperationSymbol, Proposition,
    SemanticDependency, StagedAlgebraicTheory, TheorySort, TypedSemanticEdges,
};
use crate::theory_validation::{
    TheoryValidationError, build_theory_bundles, decode_theory_artifact, decode_typed_edges,
    encode_theory_artifact, encode_typed_edges, reconstruct_typed_edges, staged_from_bundle,
    validate_theory_storage,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationRecordInput {
    pub domain: crate::identity::SemanticDeclarationDomain,
    pub source_artifact: crate::identity::StableSourceArtifactKey,
    pub qualified_name: crate::identity::StructuredName,
    pub content: SemanticContent,
    pub dependencies: Box<[StableDeclarationKey]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredDeclaration {
    pub declaration_key: StableDeclarationKey,
    pub declaration_key_encoding: Box<[u8]>,
    pub content_fingerprint: StableSemanticContentFingerprint,
    pub content_encoding: Box<[u8]>,
    pub dependencies: Box<[StableDeclarationKey]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredDeclarationGroup {
    pub group_key: StableDeclarationGroupKey,
    pub canonical_encoding: Box<[u8]>,
    pub member_keys: Box<[StableDeclarationKey]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StableSnapshotIndexes {
    pub declarations_by_digest: BTreeMap<StableDigest, Box<[DeclarationId]>>,
    pub content_by_digest: BTreeMap<StableDigest, Box<[DeclarationId]>>,
    pub dependents_by_declaration: BTreeMap<StableDeclarationKey, Box<[DeclarationId]>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasterGraphSnapshot {
    pub schema_major: u32,
    pub schema_minor: u32,
    pub normalization_contract: StableNormalizationContractId,
    pub declarations: Box<[StoredDeclaration]>,
    pub declaration_groups: Box<[StoredDeclarationGroup]>,
    pub theory_bundles: Box<[AlgebraicTheoryBundle]>,
    pub certified_model_bundles: Box<[CertifiedModelBundle]>,
    pub theory_extension_bundles: Box<[TheoryExtensionBundle]>,
    pub bool_monoid_bundles: Box<[BoolAndMonoidBundle]>,
    pub indexes: StableSnapshotIndexes,
    pub typed_semantic_edges: TypedSemanticEdges,
    pub model_typed_semantic_edges: ModelTypedSemanticEdges,
    pub extension_typed_semantic_edges: ExtensionTypedSemanticEdges,
    pub monoid_model_typed_semantic_edges: MonoidModelTypedSemanticEdges,
    pub semantic_root: StableMasterGraphRoot,
    pub artifact_byte_hash: StableSnapshotByteHash,
}

pub type Graph = MasterGraphSnapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotCompatibility {
    Exact,
    RequiresExplicitMigration,
    Unsupported,
}

pub fn assess_snapshot_compatibility(
    schema_major: u32,
    schema_minor: u32,
    normalization_contract: StableNormalizationContractId,
) -> SnapshotCompatibility {
    if schema_major == crate::canonical::SCHEMA_MAJOR
        && schema_minor == crate::canonical::SCHEMA_MINOR
        && normalization_contract == StableNormalizationContractId::MASTERGRAPH_V1_2
    {
        SnapshotCompatibility::Exact
    } else if schema_major == crate::canonical::SCHEMA_MAJOR {
        SnapshotCompatibility::RequiresExplicitMigration
    } else {
        SnapshotCompatibility::Unsupported
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotValidationError {
    Identity(StableIdentityError),
    Theory(TheoryValidationError),
    Evidence(EvidenceValidationError),
    Extension(ExtensionValidationError),
    BoolMonoid(BoolMonoidValidationError),
    Encoding(CanonicalEncodingError),
    StableHashCollision { digest: StableDigest },
    DuplicateDeclarationConflict { declaration: StableDeclarationKey },
    DuplicateGroupConflict { group: StableDeclarationGroupKey },
    GroupMemberKeyMismatch { group: StableDeclarationGroupKey },
    DeclarationOrder,
    GroupOrder,
    DeclarationIndexMismatch,
    ContentIndexMismatch,
    DependencyIndexMismatch,
    SemanticRootMismatch,
    ArtifactHashMismatch,
    InvalidSchemaVersion { major: u32, minor: u32 },
    InvalidNormalizationContract,
    InvalidArtifactTag { domain: &'static str, tag: u64 },
    TrailingArtifactBytes,
    DiagnosticSerialization(Box<str>),
}

impl fmt::Display for SnapshotValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for SnapshotValidationError {}

impl From<StableIdentityError> for SnapshotValidationError {
    fn from(value: StableIdentityError) -> Self {
        match value {
            StableIdentityError::StableHashCollision { digest } => {
                Self::StableHashCollision { digest }
            }
            other => Self::Identity(other),
        }
    }
}

impl From<CanonicalEncodingError> for SnapshotValidationError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}

impl From<TheoryValidationError> for SnapshotValidationError {
    fn from(value: TheoryValidationError) -> Self {
        Self::Theory(value)
    }
}

impl From<EvidenceValidationError> for SnapshotValidationError {
    fn from(value: EvidenceValidationError) -> Self {
        Self::Evidence(value)
    }
}

impl From<ExtensionValidationError> for SnapshotValidationError {
    fn from(value: ExtensionValidationError) -> Self {
        Self::Extension(value)
    }
}
impl From<BoolMonoidValidationError> for SnapshotValidationError {
    fn from(value: BoolMonoidValidationError) -> Self {
        Self::BoolMonoid(value)
    }
}

impl MasterGraphSnapshot {
    pub fn empty(limits: IdentityLimits) -> Result<Self, SnapshotValidationError> {
        Self::build(&[], &[], limits)
    }

    pub fn build(
        declarations: &[DeclarationRecordInput],
        groups: &[NormalizedDeclarationGroup],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        Self::build_with_algorithm(declarations, groups, limits, &Sha256V1)
    }

    pub(crate) fn build_with_algorithm(
        declarations: &[DeclarationRecordInput],
        groups: &[NormalizedDeclarationGroup],
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<Self, SnapshotValidationError> {
        let mut stored_declarations = Vec::with_capacity(declarations.len());
        for declaration in declarations {
            let content = content_fingerprint_with(&declaration.content, limits, algorithm)?;
            let key = declaration_key_with(
                &DeclarationIdentityInput {
                    domain: declaration.domain,
                    source_artifact: declaration.source_artifact,
                    qualified_name: declaration.qualified_name.clone(),
                    content_fingerprint: content.identity,
                },
                limits,
                algorithm,
            )?;
            let mut dependencies = declaration.dependencies.to_vec();
            dependencies.sort_unstable();
            dependencies.dedup();
            stored_declarations.push(StoredDeclaration {
                declaration_key: key.identity,
                declaration_key_encoding: key.canonical_bytes,
                content_fingerprint: content.identity,
                content_encoding: content.canonical_bytes,
                dependencies: dependencies.into_boxed_slice(),
            });
        }
        let mut stored_groups = Vec::with_capacity(groups.len());
        for group in groups {
            let computed = declaration_group_key_with(group, limits, algorithm)?;
            stored_groups.push(StoredDeclarationGroup {
                group_key: computed.key,
                canonical_encoding: computed.canonical_bytes,
                member_keys: computed.member_keys,
            });
        }
        Self::from_stored_with_algorithm(stored_declarations, stored_groups, limits, algorithm)
    }

    pub fn extend(
        &self,
        declarations: &[DeclarationRecordInput],
        groups: &[NormalizedDeclarationGroup],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        self.validate(limits)?;
        let delta = Self::build(declarations, groups, limits)?;
        let mut stored_declarations = self.declarations.to_vec();
        stored_declarations.extend_from_slice(&delta.declarations);
        let mut stored_groups = self.declaration_groups.to_vec();
        stored_groups.extend_from_slice(&delta.declaration_groups);
        let mut snapshot = Self::from_stored_with_algorithm(
            stored_declarations,
            stored_groups,
            limits,
            &Sha256V1,
        )?;
        snapshot.install_theories(self.theory_bundles.clone(), limits, &Sha256V1)?;
        snapshot.install_models(self.certified_model_bundles.clone(), limits, &Sha256V1)?;
        snapshot.install_extensions(self.theory_extension_bundles.clone(), limits, &Sha256V1)?;
        snapshot.install_bool_monoids(self.bool_monoid_bundles.clone(), limits, &Sha256V1)?;
        Ok(snapshot)
    }

    pub fn extend_theories(
        &self,
        theories: &[StagedAlgebraicTheory],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        self.validate(limits)?;
        let mut all: Vec<_> = self.theory_bundles.iter().map(staged_from_bundle).collect();
        all.extend_from_slice(theories);
        let bundles = build_theory_bundles(&all, limits)?;
        let staged_models = self
            .certified_model_bundles
            .iter()
            .map(staged_from_certified_bundle)
            .collect::<Result<Vec<_>, _>>()?;
        let mut snapshot = self.clone();
        snapshot.install_theories(bundles, limits, &Sha256V1)?;
        let models =
            build_certified_model_bundles(&staged_models, &snapshot.theory_bundles, limits)?;
        snapshot.install_models(models, limits, &Sha256V1)?;
        snapshot.validate(limits)?;
        Ok(snapshot)
    }

    pub fn extend_certified_models(
        &self,
        models: &[StagedCertifiedModelBundle],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        self.validate(limits)?;
        let mut all = self
            .certified_model_bundles
            .iter()
            .map(staged_from_certified_bundle)
            .collect::<Result<Vec<_>, _>>()?;
        all.extend_from_slice(models);
        let bundles = build_certified_model_bundles(&all, &self.theory_bundles, limits)?;
        let mut snapshot = self.clone();
        snapshot.install_models(bundles, limits, &Sha256V1)?;
        snapshot.validate(limits)?;
        Ok(snapshot)
    }

    pub fn extend_theory_extensions(
        &self,
        extensions: &[StagedTheoryExtension],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        self.validate(limits)?;
        let parent_by_key: BTreeMap<_, _> = self
            .theory_bundles
            .iter()
            .map(|p| (p.theory.declaration_key, p))
            .collect();
        let mut all = self
            .theory_extension_bundles
            .iter()
            .map(|bundle| {
                let parent = parent_by_key
                    .get(&bundle.parent_declaration_key)
                    .copied()
                    .ok_or(ExtensionValidationError::MissingParent(
                        bundle.parent_declaration_key,
                    ))?;
                staged_from_extension_bundle(bundle, parent)
            })
            .collect::<Result<Vec<_>, ExtensionValidationError>>()?;
        all.extend_from_slice(extensions);
        let bundles = build_extension_bundles(&all, &self.theory_bundles, limits)?;
        let mut snapshot = self.clone();
        snapshot.install_extensions(bundles, limits, &Sha256V1)?;
        snapshot.validate(limits)?;
        Ok(snapshot)
    }

    pub fn extend_bool_monoid_models(
        &self,
        models: &[StagedBoolAndMonoidBundle],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        self.validate(limits)?;
        let mut all = self
            .bool_monoid_bundles
            .iter()
            .map(|b| b.normalized_source.clone())
            .collect::<Vec<_>>();
        all.extend_from_slice(models);
        let bundles = build_bool_monoid_bundles(
            &all,
            &self.theory_extension_bundles,
            &self.theory_bundles,
            &self.certified_model_bundles,
            limits,
        )?;
        let mut snapshot = self.clone();
        snapshot.install_bool_monoids(bundles, limits, &Sha256V1)?;
        snapshot.validate(limits)?;
        Ok(snapshot)
    }

    fn from_stored_with_algorithm(
        mut stored_declarations: Vec<StoredDeclaration>,
        mut stored_groups: Vec<StoredDeclarationGroup>,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<Self, SnapshotValidationError> {
        stored_declarations.sort_unstable_by(|left, right| {
            (left.declaration_key, &left.declaration_key_encoding)
                .cmp(&(right.declaration_key, &right.declaration_key_encoding))
        });
        stored_groups.sort_unstable_by(|left, right| {
            (left.group_key, &left.canonical_encoding)
                .cmp(&(right.group_key, &right.canonical_encoding))
        });
        detect_collisions(&stored_declarations, &stored_groups)?;
        deduplicate_declarations(&mut stored_declarations)?;
        deduplicate_groups(&mut stored_groups)?;
        validate_group_member_keys(&stored_groups, limits, algorithm)?;
        let indexes = reconstruct_indexes(&stored_declarations)?;
        let semantic_root = compute_semantic_root(
            &stored_declarations,
            &stored_groups,
            &[],
            &[],
            &[],
            &[],
            limits,
            algorithm,
        )?;
        let mut snapshot = Self {
            schema_major: crate::canonical::SCHEMA_MAJOR,
            schema_minor: crate::canonical::SCHEMA_MINOR,
            normalization_contract: StableNormalizationContractId::MASTERGRAPH_V1_2,
            declarations: stored_declarations.into_boxed_slice(),
            declaration_groups: stored_groups.into_boxed_slice(),
            theory_bundles: Box::new([]),
            certified_model_bundles: Box::new([]),
            theory_extension_bundles: Box::new([]),
            bool_monoid_bundles: Box::new([]),
            indexes,
            typed_semantic_edges: TypedSemanticEdges::default(),
            model_typed_semantic_edges: ModelTypedSemanticEdges::default(),
            extension_typed_semantic_edges: ExtensionTypedSemanticEdges::default(),
            monoid_model_typed_semantic_edges: MonoidModelTypedSemanticEdges::default(),
            semantic_root,
            artifact_byte_hash: StableSnapshotByteHash(StableDigest::ZERO),
        };
        let artifact = snapshot.encode_artifact(limits)?;
        snapshot.artifact_byte_hash = StableSnapshotByteHash(algorithm.digest(&artifact));
        Ok(snapshot)
    }

    fn install_theories(
        &mut self,
        bundles: Box<[AlgebraicTheoryBundle]>,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<(), SnapshotValidationError> {
        let edges = reconstruct_typed_edges(&bundles)?;
        self.theory_bundles = bundles;
        self.typed_semantic_edges = edges;
        self.semantic_root = compute_semantic_root(
            &self.declarations,
            &self.declaration_groups,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.theory_extension_bundles,
            &self.bool_monoid_bundles,
            limits,
            algorithm,
        )?;
        let artifact = self.encode_artifact(limits)?;
        self.artifact_byte_hash = StableSnapshotByteHash(algorithm.digest(&artifact));
        Ok(())
    }

    fn install_models(
        &mut self,
        bundles: Box<[CertifiedModelBundle]>,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<(), SnapshotValidationError> {
        let edges = reconstruct_model_edges(&bundles);
        self.certified_model_bundles = bundles;
        self.model_typed_semantic_edges = edges;
        self.semantic_root = compute_semantic_root(
            &self.declarations,
            &self.declaration_groups,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.theory_extension_bundles,
            &self.bool_monoid_bundles,
            limits,
            algorithm,
        )?;
        let artifact = self.encode_artifact(limits)?;
        self.artifact_byte_hash = StableSnapshotByteHash(algorithm.digest(&artifact));
        Ok(())
    }

    fn install_extensions(
        &mut self,
        bundles: Box<[TheoryExtensionBundle]>,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<(), SnapshotValidationError> {
        self.extension_typed_semantic_edges = reconstruct_extension_edges(&bundles);
        self.theory_extension_bundles = bundles;
        self.semantic_root = compute_semantic_root(
            &self.declarations,
            &self.declaration_groups,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.theory_extension_bundles,
            &self.bool_monoid_bundles,
            limits,
            algorithm,
        )?;
        let artifact = self.encode_artifact(limits)?;
        self.artifact_byte_hash = StableSnapshotByteHash(algorithm.digest(&artifact));
        Ok(())
    }

    fn install_bool_monoids(
        &mut self,
        bundles: Box<[BoolAndMonoidBundle]>,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<(), SnapshotValidationError> {
        self.monoid_model_typed_semantic_edges = reconstruct_monoid_model_edges(&bundles);
        self.bool_monoid_bundles = bundles;
        self.semantic_root = compute_semantic_root(
            &self.declarations,
            &self.declaration_groups,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.theory_extension_bundles,
            &self.bool_monoid_bundles,
            limits,
            algorithm,
        )?;
        let artifact = self.encode_artifact(limits)?;
        self.artifact_byte_hash = StableSnapshotByteHash(algorithm.digest(&artifact));
        Ok(())
    }

    pub fn validate(&self, limits: IdentityLimits) -> Result<(), SnapshotValidationError> {
        self.validate_with_algorithm(limits, &Sha256V1)
    }

    fn validate_with_algorithm(
        &self,
        limits: IdentityLimits,
        algorithm: &dyn StableDigestAlgorithm,
    ) -> Result<(), SnapshotValidationError> {
        if (self.schema_major, self.schema_minor)
            != (
                crate::canonical::SCHEMA_MAJOR,
                crate::canonical::SCHEMA_MINOR,
            )
        {
            return Err(SnapshotValidationError::InvalidSchemaVersion {
                major: self.schema_major,
                minor: self.schema_minor,
            });
        }
        if self.normalization_contract != StableNormalizationContractId::MASTERGRAPH_V1_2 {
            return Err(SnapshotValidationError::InvalidNormalizationContract);
        }
        if !self.declarations.windows(2).all(|pair| {
            (&pair[0].declaration_key, &pair[0].declaration_key_encoding)
                <= (&pair[1].declaration_key, &pair[1].declaration_key_encoding)
        }) {
            return Err(SnapshotValidationError::DeclarationOrder);
        }
        if !self.declaration_groups.windows(2).all(|pair| {
            (&pair[0].group_key, &pair[0].canonical_encoding)
                <= (&pair[1].group_key, &pair[1].canonical_encoding)
        }) {
            return Err(SnapshotValidationError::GroupOrder);
        }
        detect_collisions(&self.declarations, &self.declaration_groups)?;
        validate_group_member_keys(&self.declaration_groups, limits, algorithm)?;
        for declaration in &self.declarations {
            if algorithm.digest(&declaration.declaration_key_encoding)
                != declaration.declaration_key.0
                || algorithm.digest(&declaration.content_encoding)
                    != declaration.content_fingerprint.0
            {
                return Err(SnapshotValidationError::SemanticRootMismatch);
            }
        }
        for group in &self.declaration_groups {
            if algorithm.digest(&group.canonical_encoding) != group.group_key.0 {
                return Err(SnapshotValidationError::SemanticRootMismatch);
            }
        }
        let expected_indexes = reconstruct_indexes(&self.declarations)?;
        if self.indexes.declarations_by_digest != expected_indexes.declarations_by_digest {
            return Err(SnapshotValidationError::DeclarationIndexMismatch);
        }
        if self.indexes.content_by_digest != expected_indexes.content_by_digest {
            return Err(SnapshotValidationError::ContentIndexMismatch);
        }
        if self.indexes.dependents_by_declaration != expected_indexes.dependents_by_declaration {
            return Err(SnapshotValidationError::DependencyIndexMismatch);
        }
        validate_theory_storage(&self.theory_bundles, &self.typed_semantic_edges, limits)?;
        validate_model_storage(
            &self.certified_model_bundles,
            &self.theory_bundles,
            &self.model_typed_semantic_edges,
            limits,
        )?;
        validate_extension_storage(
            &self.theory_extension_bundles,
            &self.theory_bundles,
            &self.extension_typed_semantic_edges,
            limits,
        )?;
        validate_bool_monoid_storage(
            &self.bool_monoid_bundles,
            &self.theory_extension_bundles,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.monoid_model_typed_semantic_edges,
            limits,
        )?;
        let root = compute_semantic_root(
            &self.declarations,
            &self.declaration_groups,
            &self.theory_bundles,
            &self.certified_model_bundles,
            &self.theory_extension_bundles,
            &self.bool_monoid_bundles,
            limits,
            algorithm,
        )?;
        if root != self.semantic_root {
            return Err(SnapshotValidationError::SemanticRootMismatch);
        }
        let artifact = self.encode_artifact(limits)?;
        if StableSnapshotByteHash(algorithm.digest(&artifact)) != self.artifact_byte_hash {
            return Err(SnapshotValidationError::ArtifactHashMismatch);
        }
        Ok(())
    }

    pub fn to_canonical_bytes(
        &self,
        limits: IdentityLimits,
    ) -> Result<Box<[u8]>, SnapshotValidationError> {
        self.validate(limits)?;
        Ok(self.encode_artifact(limits)?.into_boxed_slice())
    }

    pub fn from_canonical_bytes(
        bytes: &[u8],
        limits: IdentityLimits,
    ) -> Result<Self, SnapshotValidationError> {
        let mut reader = CanonicalReader::artifact(bytes, limits.encoding)?;
        let schema_major = reader.read_u32()?;
        let schema_minor = reader.read_u32()?;
        let normalization_contract = StableNormalizationContractId(reader.read_digest()?);
        let semantic_root = StableMasterGraphRoot(reader.read_digest()?);

        let declaration_count = reader.read_len()?;
        let mut declarations = Vec::with_capacity(declaration_count);
        for _ in 0..declaration_count {
            let declaration_key = StableDeclarationKey(reader.read_digest()?);
            let declaration_key_encoding = reader.read_bytes()?.to_vec().into_boxed_slice();
            let content_fingerprint = StableSemanticContentFingerprint(reader.read_digest()?);
            let content_encoding = reader.read_bytes()?.to_vec().into_boxed_slice();
            let dependency_count = reader.read_len()?;
            let mut dependencies = Vec::with_capacity(dependency_count);
            for _ in 0..dependency_count {
                dependencies.push(StableDeclarationKey(reader.read_digest()?));
            }
            declarations.push(StoredDeclaration {
                declaration_key,
                declaration_key_encoding,
                content_fingerprint,
                content_encoding,
                dependencies: dependencies.into_boxed_slice(),
            });
        }

        let group_count = reader.read_len()?;
        let mut declaration_groups = Vec::with_capacity(group_count);
        for _ in 0..group_count {
            let group_key = StableDeclarationGroupKey(reader.read_digest()?);
            let canonical_encoding = reader.read_bytes()?.to_vec().into_boxed_slice();
            let member_count = reader.read_len()?;
            let mut member_keys = Vec::with_capacity(member_count);
            for _ in 0..member_count {
                member_keys.push(StableDeclarationKey(reader.read_digest()?));
            }
            declaration_groups.push(StoredDeclarationGroup {
                group_key,
                canonical_encoding,
                member_keys: member_keys.into_boxed_slice(),
            });
        }
        let indexes = decode_indexes(&mut reader)?;
        let (theory_bundles, typed_semantic_edges) = if reader.is_finished() {
            (
                Vec::<AlgebraicTheoryBundle>::new().into_boxed_slice(),
                TypedSemanticEdges::default(),
            )
        } else {
            let tag = reader.read_u16()?;
            if tag != 0x1202 {
                return Err(SnapshotValidationError::InvalidArtifactTag {
                    domain: "MasterGraph optional theory section",
                    tag: u64::from(tag),
                });
            }
            let count = reader.read_len()?;
            let mut staged = Vec::with_capacity(count);
            for _ in 0..count {
                staged.push(decode_theory_artifact(&mut reader)?);
            }
            let bundles = build_theory_bundles(&staged, limits)?;
            let edges = decode_typed_edges(&mut reader)?;
            (bundles, edges)
        };
        let (certified_model_bundles, model_typed_semantic_edges) = if reader.is_finished() {
            (
                Vec::<CertifiedModelBundle>::new().into_boxed_slice(),
                ModelTypedSemanticEdges::default(),
            )
        } else {
            let count = reader.read_len()?;
            let mut staged = Vec::with_capacity(count);
            for _ in 0..count {
                staged.push(decode_model_artifact(&mut reader)?);
            }
            let bundles = build_certified_model_bundles(&staged, &theory_bundles, limits)?;
            let edges = decode_model_edges(&mut reader)?;
            (bundles, edges)
        };
        let (theory_extension_bundles, extension_typed_semantic_edges) = if reader.is_finished() {
            (
                Vec::<TheoryExtensionBundle>::new().into_boxed_slice(),
                ExtensionTypedSemanticEdges::default(),
            )
        } else {
            let tag = reader.read_u16()?;
            if tag != 0x1204 {
                return Err(SnapshotValidationError::InvalidArtifactTag {
                    domain: "MasterGraph theory extension section",
                    tag: u64::from(tag),
                });
            }
            let mut staged = Vec::with_capacity(reader.read_len()?);
            for _ in 0..staged.capacity() {
                staged.push(decode_extension_artifact(&mut reader)?);
            }
            let bundles = build_extension_bundles(&staged, &theory_bundles, limits)?;
            let decoded = decode_extension_edges(&mut reader)?;
            if decoded != reconstruct_extension_edges(&bundles) {
                return Err(SnapshotValidationError::Extension(
                    ExtensionValidationError::TypedEdgeMismatch,
                ));
            }
            (bundles, decoded)
        };
        let (bool_monoid_bundles, monoid_model_typed_semantic_edges) = if reader.is_finished() {
            (
                Vec::<BoolAndMonoidBundle>::new().into_boxed_slice(),
                MonoidModelTypedSemanticEdges::default(),
            )
        } else {
            let tag = reader.read_u16()?;
            if tag != 0x1401 {
                return Err(SnapshotValidationError::InvalidArtifactTag {
                    domain: "MasterGraph Bool Monoid section",
                    tag: u64::from(tag),
                });
            }
            let mut staged = Vec::with_capacity(reader.read_len()?);
            for _ in 0..staged.capacity() {
                staged.push(decode_bool_monoid_artifact(&mut reader)?);
            }
            let bundles = build_bool_monoid_bundles(
                &staged,
                &theory_extension_bundles,
                &theory_bundles,
                &certified_model_bundles,
                limits,
            )?;
            let edges = decode_monoid_edges(&mut reader)?;
            if edges != reconstruct_monoid_model_edges(&bundles) {
                return Err(SnapshotValidationError::BoolMonoid(
                    BoolMonoidValidationError::TypedEdgeMismatch,
                ));
            }
            (bundles, edges)
        };
        if !reader.is_finished() {
            return Err(SnapshotValidationError::TrailingArtifactBytes);
        }
        let mut snapshot = Self {
            schema_major,
            schema_minor,
            normalization_contract,
            declarations: declarations.into_boxed_slice(),
            declaration_groups: declaration_groups.into_boxed_slice(),
            theory_bundles,
            certified_model_bundles,
            theory_extension_bundles,
            bool_monoid_bundles,
            indexes,
            typed_semantic_edges,
            model_typed_semantic_edges,
            extension_typed_semantic_edges,
            monoid_model_typed_semantic_edges,
            semantic_root,
            artifact_byte_hash: StableSnapshotByteHash(Sha256V1.digest(bytes)),
        };
        snapshot.validate(limits)?;
        let regenerated = snapshot.encode_artifact(limits)?;
        if regenerated != bytes {
            return Err(SnapshotValidationError::ArtifactHashMismatch);
        }
        snapshot.artifact_byte_hash = StableSnapshotByteHash(Sha256V1.digest(&regenerated));
        Ok(snapshot)
    }

    pub fn diagnostic_json(&self) -> Result<String, SnapshotValidationError> {
        serde_json::to_string_pretty(self).map_err(|error| {
            SnapshotValidationError::DiagnosticSerialization(error.to_string().into())
        })
    }

    fn encode_artifact(&self, limits: IdentityLimits) -> Result<Vec<u8>, SnapshotValidationError> {
        let mut writer = CanonicalWriter::artifact(limits.encoding)?;
        writer.write_u32(self.schema_major)?;
        writer.write_u32(self.schema_minor)?;
        writer.write_digest(self.normalization_contract.0)?;
        writer.write_digest(self.semantic_root.0)?;
        writer.write_len(self.declarations.len())?;
        for declaration in &self.declarations {
            writer.write_digest(declaration.declaration_key.0)?;
            writer.write_bytes(&declaration.declaration_key_encoding)?;
            writer.write_digest(declaration.content_fingerprint.0)?;
            writer.write_bytes(&declaration.content_encoding)?;
            writer.write_len(declaration.dependencies.len())?;
            for dependency in &declaration.dependencies {
                writer.write_digest(dependency.0)?;
            }
        }
        writer.write_len(self.declaration_groups.len())?;
        for group in &self.declaration_groups {
            writer.write_digest(group.group_key.0)?;
            writer.write_bytes(&group.canonical_encoding)?;
            writer.write_len(group.member_keys.len())?;
            for member in &group.member_keys {
                writer.write_digest(member.0)?;
            }
        }
        encode_indexes(&self.indexes, &mut writer)?;
        if !self.theory_bundles.is_empty() {
            writer.write_u16(0x1202)?;
            writer.write_len(self.theory_bundles.len())?;
            for bundle in &self.theory_bundles {
                encode_theory_artifact(&staged_from_bundle(bundle), &mut writer)?;
            }
            encode_typed_edges(&self.typed_semantic_edges, &mut writer)?;
        }
        if !self.certified_model_bundles.is_empty() || !self.theory_extension_bundles.is_empty() {
            writer.write_len(self.certified_model_bundles.len())?;
            for bundle in &self.certified_model_bundles {
                encode_model_artifact(&staged_from_certified_bundle(bundle)?, &mut writer)?;
            }
            encode_model_edges(&self.model_typed_semantic_edges, &mut writer)?;
        }
        if !self.theory_extension_bundles.is_empty() {
            writer.write_u16(0x1204)?;
            writer.write_len(self.theory_extension_bundles.len())?;
            let parents: BTreeMap<_, _> = self
                .theory_bundles
                .iter()
                .map(|p| (p.theory.declaration_key, p))
                .collect();
            for bundle in &self.theory_extension_bundles {
                let parent = parents.get(&bundle.parent_declaration_key).copied().ok_or(
                    ExtensionValidationError::MissingParent(bundle.parent_declaration_key),
                )?;
                encode_extension_artifact(
                    &staged_from_extension_bundle(bundle, parent)?,
                    &mut writer,
                )?;
            }
            encode_extension_edges(&self.extension_typed_semantic_edges, &mut writer)?;
        }
        if !self.bool_monoid_bundles.is_empty() {
            writer.write_u16(0x1401)?;
            writer.write_len(self.bool_monoid_bundles.len())?;
            for bundle in &self.bool_monoid_bundles {
                encode_bool_monoid_artifact(&bundle.normalized_source, &mut writer)?;
            }
            encode_monoid_edges(&self.monoid_model_typed_semantic_edges, &mut writer)?;
        }
        Ok(writer.into_bytes())
    }

    pub fn value_space_by_declaration_key(&self, key: StableDeclarationKey) -> Option<&ValueSpace> {
        self.certified_model_bundles
            .iter()
            .flat_map(|bundle| bundle.core.value_spaces.iter())
            .find(|value| value.declaration_key == key)
    }

    pub fn morphism_by_declaration_key(&self, key: StableDeclarationKey) -> Option<&Morphism> {
        self.certified_model_bundles
            .iter()
            .flat_map(|bundle| bundle.core.morphisms.iter())
            .chain(
                self.bool_monoid_bundles
                    .iter()
                    .map(|bundle| &bundle.bool_true),
            )
            .find(|value| value.declaration_key == key)
    }

    pub fn model_by_declaration_key(&self, key: StableDeclarationKey) -> Option<&AlgebraicModel> {
        self.certified_model_bundles
            .iter()
            .map(|bundle| &bundle.core.model)
            .chain(self.bool_monoid_bundles.iter().map(|bundle| &bundle.model))
            .find(|value| value.declaration_key == key)
    }

    pub fn models_for_theory(
        &self,
        theory: AlgebraicTheoryId,
    ) -> impl Iterator<Item = &AlgebraicModel> {
        self.certified_model_bundles
            .iter()
            .map(|bundle| &bundle.core.model)
            .chain(self.bool_monoid_bundles.iter().map(|bundle| &bundle.model))
            .filter(move |model| model.theory == theory)
    }

    pub fn model_sort_interpretations(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&[crate::model::SortInterpretation]> {
        self.certified_model_bundles
            .iter()
            .map(|bundle| &bundle.core.model)
            .chain(self.bool_monoid_bundles.iter().map(|bundle| &bundle.model))
            .find(|candidate| candidate.id == model)
            .map(|model| model.sort_interpretations.as_ref())
    }

    pub fn model_operation_interpretations(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&[crate::model::OperationInterpretation]> {
        self.certified_model_bundles
            .iter()
            .map(|bundle| &bundle.core.model)
            .chain(self.bool_monoid_bundles.iter().map(|bundle| &bundle.model))
            .find(|candidate| candidate.id == model)
            .map(|model| model.operation_interpretations.as_ref())
    }

    pub fn model_law_evidence(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&[crate::evidence::LawEvidenceBinding]> {
        self.certified_model_bundles
            .iter()
            .map(|bundle| &bundle.core.model)
            .chain(self.bool_monoid_bundles.iter().map(|bundle| &bundle.model))
            .find(|candidate| candidate.id == model)
            .map(|model| model.law_evidence.as_ref())
    }

    pub fn evidence_by_declaration_key(
        &self,
        key: StableDeclarationKey,
    ) -> Option<&crate::evidence::Evidence> {
        self.certified_model_bundles
            .iter()
            .flat_map(|bundle| bundle.evidence.iter())
            .chain(
                self.bool_monoid_bundles
                    .iter()
                    .flat_map(|bundle| bundle.local_evidence.iter()),
            )
            .find(|value| value.declaration_key == key)
    }

    pub fn reduce_model_to_parent(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&crate::reduct::ModelReduct> {
        self.bool_monoid_bundles
            .iter()
            .find(|b| b.model.id == model)
            .map(|b| &b.parent_reduct)
    }
    pub fn model_effective_operation_interpretations(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&[crate::model::OperationInterpretation]> {
        self.bool_monoid_bundles
            .iter()
            .find(|b| b.model.id == model)
            .map(|b| b.model.operation_interpretations.as_ref())
            .or_else(|| self.model_operation_interpretations(model))
    }
    pub fn model_effective_law_evidence(
        &self,
        model: crate::model::AlgebraicModelId,
    ) -> Option<&[crate::evidence::LawEvidenceBinding]> {
        self.bool_monoid_bundles
            .iter()
            .find(|b| b.model.id == model)
            .map(|b| b.model.law_evidence.as_ref())
            .or_else(|| self.model_law_evidence(model))
    }

    pub fn theory_by_declaration_key(&self, key: StableDeclarationKey) -> Option<&AlgebraicTheory> {
        self.theory_bundles
            .iter()
            .map(|bundle| &bundle.theory)
            .chain(
                self.theory_extension_bundles
                    .iter()
                    .map(|bundle| &bundle.theory),
            )
            .find(|theory| theory.declaration_key == key)
    }

    pub fn theory_parents(
        &self,
        theory: AlgebraicTheoryId,
    ) -> impl Iterator<Item = AlgebraicTheoryId> + '_ {
        self.theory_extension_bundles
            .iter()
            .filter(move |b| b.theory.id == theory)
            .map(|b| b.extension.parent)
    }
    pub fn theory_extensions(
        &self,
        theory: AlgebraicTheoryId,
    ) -> impl Iterator<Item = &crate::extension::TheoryExtension> {
        self.theory_extension_bundles
            .iter()
            .filter(move |b| b.theory.id == theory)
            .map(|b| &b.extension)
    }
    pub fn theory_local_operations(&self, theory: AlgebraicTheoryId) -> Option<&[OperationSymbol]> {
        self.theory_extension_bundles
            .iter()
            .find(|b| b.theory.id == theory)
            .map(|b| b.local_operations.as_ref())
            .or_else(|| {
                self.theory_bundles
                    .iter()
                    .find(|b| b.theory.id == theory)
                    .map(|b| b.operations.as_ref())
            })
    }
    pub fn theory_effective_operations(
        &self,
        theory: AlgebraicTheoryId,
    ) -> Option<&[crate::extension::EffectiveTheoryMember<crate::theory::OperationSymbolId>]> {
        self.theory_extension_bundles
            .iter()
            .find(|b| b.theory.id == theory)
            .map(|b| b.flattened_view.operations.as_ref())
    }
    pub fn theory_local_laws(&self, theory: AlgebraicTheoryId) -> Option<&[Law]> {
        self.theory_extension_bundles
            .iter()
            .find(|b| b.theory.id == theory)
            .map(|b| b.local_laws.as_ref())
            .or_else(|| {
                self.theory_bundles
                    .iter()
                    .find(|b| b.theory.id == theory)
                    .map(|b| b.laws.as_ref())
            })
    }
    pub fn theory_effective_laws(
        &self,
        theory: AlgebraicTheoryId,
    ) -> Option<&[crate::extension::EffectiveTheoryMember<crate::theory::LawId>]> {
        self.theory_extension_bundles
            .iter()
            .find(|b| b.theory.id == theory)
            .map(|b| b.flattened_view.laws.as_ref())
    }
    pub fn theory_inclusion(
        &self,
        theory: AlgebraicTheoryId,
    ) -> Option<&crate::extension::TheoryMorphism> {
        self.theory_extension_bundles
            .iter()
            .find(|b| b.theory.id == theory)
            .map(|b| &b.inclusion)
    }

    pub fn theory_sorts(&self, theory: AlgebraicTheoryId) -> Option<&[TheorySort]> {
        self.theory_bundles
            .iter()
            .find(|bundle| bundle.theory.id == theory)
            .map(|bundle| bundle.sorts.as_ref())
    }

    pub fn theory_operations(&self, theory: AlgebraicTheoryId) -> Option<&[OperationSymbol]> {
        self.theory_bundles
            .iter()
            .find(|bundle| bundle.theory.id == theory)
            .map(|bundle| bundle.operations.as_ref())
    }

    pub fn theory_laws(&self, theory: AlgebraicTheoryId) -> Option<&[Law]> {
        self.theory_bundles
            .iter()
            .find(|bundle| bundle.theory.id == theory)
            .map(|bundle| bundle.laws.as_ref())
    }

    pub fn law_proposition(&self, law: crate::theory::LawId) -> Option<&Proposition> {
        let proposition = self
            .theory_bundles
            .iter()
            .flat_map(|bundle| bundle.laws.iter())
            .find(|candidate| candidate.id == law)?
            .proposition;
        self.theory_bundles
            .iter()
            .flat_map(|bundle| bundle.propositions.iter())
            .find(|candidate| candidate.id == proposition)
    }

    pub fn proposition_dependencies(
        &self,
        proposition: crate::theory::PropositionId,
    ) -> Option<(&[SemanticDependency], &[SemanticDependency])> {
        let direct = self
            .typed_semantic_edges
            .proposition_direct_dependencies
            .iter()
            .find(|(candidate, _)| *candidate == proposition)?
            .1
            .as_ref();
        let closure = self
            .typed_semantic_edges
            .proposition_dependency_closure
            .iter()
            .find(|(candidate, _)| *candidate == proposition)?
            .1
            .as_ref();
        Some((direct, closure))
    }
}

fn deduplicate_declarations(
    declarations: &mut Vec<StoredDeclaration>,
) -> Result<(), SnapshotValidationError> {
    for pair in declarations.windows(2) {
        if pair[0].declaration_key == pair[1].declaration_key && pair[0] != pair[1] {
            return Err(SnapshotValidationError::DuplicateDeclarationConflict {
                declaration: pair[0].declaration_key,
            });
        }
    }
    declarations.dedup();
    Ok(())
}

fn deduplicate_groups(
    groups: &mut Vec<StoredDeclarationGroup>,
) -> Result<(), SnapshotValidationError> {
    for pair in groups.windows(2) {
        if pair[0].group_key == pair[1].group_key && pair[0] != pair[1] {
            return Err(SnapshotValidationError::DuplicateGroupConflict {
                group: pair[0].group_key,
            });
        }
    }
    groups.dedup();
    Ok(())
}

fn validate_group_member_keys(
    groups: &[StoredDeclarationGroup],
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<(), SnapshotValidationError> {
    for group in groups {
        for (ordinal, actual) in group.member_keys.iter().enumerate() {
            let ordinal = u32::try_from(ordinal).map_err(|_| {
                SnapshotValidationError::GroupMemberKeyMismatch {
                    group: group.group_key,
                }
            })?;
            let expected =
                declaration_group_member_key_with(group.group_key, ordinal, limits, algorithm)?;
            if *actual != expected {
                return Err(SnapshotValidationError::GroupMemberKeyMismatch {
                    group: group.group_key,
                });
            }
        }
    }
    Ok(())
}

fn detect_collisions(
    declarations: &[StoredDeclaration],
    groups: &[StoredDeclarationGroup],
) -> Result<(), SnapshotValidationError> {
    let mut declaration_bytes: BTreeMap<StableDigest, &[u8]> = BTreeMap::new();
    let mut content_bytes: BTreeMap<StableDigest, &[u8]> = BTreeMap::new();
    for declaration in declarations {
        insert_collision_checked(
            &mut declaration_bytes,
            declaration.declaration_key.0,
            &declaration.declaration_key_encoding,
        )?;
        insert_collision_checked(
            &mut content_bytes,
            declaration.content_fingerprint.0,
            &declaration.content_encoding,
        )?;
    }
    let mut group_bytes: BTreeMap<StableDigest, &[u8]> = BTreeMap::new();
    for group in groups {
        insert_collision_checked(
            &mut group_bytes,
            group.group_key.0,
            &group.canonical_encoding,
        )?;
    }
    Ok(())
}

fn insert_collision_checked<'a>(
    index: &mut BTreeMap<StableDigest, &'a [u8]>,
    digest: StableDigest,
    bytes: &'a [u8],
) -> Result<(), SnapshotValidationError> {
    if let Some(previous) = index.get(&digest) {
        if *previous != bytes {
            return Err(SnapshotValidationError::StableHashCollision { digest });
        }
    } else {
        index.insert(digest, bytes);
    }
    Ok(())
}

fn reconstruct_indexes(
    declarations: &[StoredDeclaration],
) -> Result<StableSnapshotIndexes, SnapshotValidationError> {
    let mut declaration = BTreeMap::<StableDigest, Vec<DeclarationId>>::new();
    let mut content = BTreeMap::<StableDigest, Vec<DeclarationId>>::new();
    let mut dependencies = BTreeMap::<StableDeclarationKey, Vec<DeclarationId>>::new();
    for (index, item) in declarations.iter().enumerate() {
        let id = DeclarationId(
            u32::try_from(index).map_err(|_| SnapshotValidationError::DeclarationIndexMismatch)?,
        );
        declaration
            .entry(item.declaration_key.0)
            .or_default()
            .push(id);
        content
            .entry(item.content_fingerprint.0)
            .or_default()
            .push(id);
        for dependency in &item.dependencies {
            dependencies.entry(*dependency).or_default().push(id);
        }
    }
    Ok(StableSnapshotIndexes {
        declarations_by_digest: boxed_index(declaration),
        content_by_digest: boxed_index(content),
        dependents_by_declaration: boxed_index(dependencies),
    })
}

fn boxed_index<K: Ord>(
    input: BTreeMap<K, Vec<DeclarationId>>,
) -> BTreeMap<K, Box<[DeclarationId]>> {
    input
        .into_iter()
        .map(|(key, values)| (key, values.into_boxed_slice()))
        .collect()
}

fn compute_semantic_root(
    declarations: &[StoredDeclaration],
    groups: &[StoredDeclarationGroup],
    theories: &[AlgebraicTheoryBundle],
    models: &[CertifiedModelBundle],
    extensions: &[TheoryExtensionBundle],
    monoids: &[BoolAndMonoidBundle],
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<StableMasterGraphRoot, SnapshotValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::SnapshotSemanticRoot,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_len(declarations.len())?;
    for declaration in declarations {
        writer.write_digest(declaration.declaration_key.0)?;
        writer.write_bytes(&declaration.declaration_key_encoding)?;
        writer.write_digest(declaration.content_fingerprint.0)?;
        writer.write_bytes(&declaration.content_encoding)?;
        writer.write_len(declaration.dependencies.len())?;
        for dependency in &declaration.dependencies {
            writer.write_digest(dependency.0)?;
        }
    }
    writer.write_len(groups.len())?;
    for group in groups {
        writer.write_digest(group.group_key.0)?;
        writer.write_bytes(&group.canonical_encoding)?;
        writer.write_len(group.member_keys.len())?;
        for member in &group.member_keys {
            writer.write_digest(member.0)?;
        }
    }
    if !theories.is_empty() {
        writer.write_u16(0x1202)?;
        writer.write_len(theories.len())?;
        for bundle in theories {
            writer.write_digest(bundle.theory.declaration_key.0)?;
            writer.write_digest(bundle.theory.content_fingerprint.0)?;
            writer.write_bytes(&bundle.canonical_theory_bytes)?;
        }
    }
    if !models.is_empty() {
        writer.write_u16(0x1303)?;
        writer.write_len(models.len())?;
        for bundle in models {
            writer.write_digest(bundle.core.model.declaration_key.0)?;
            writer.write_digest(bundle.core.model.content_fingerprint.0)?;
            writer.write_bytes(&bundle.canonical_bundle_bytes)?;
        }
    }
    if !extensions.is_empty() {
        writer.write_u16(0x1204)?;
        writer.write_len(extensions.len())?;
        for bundle in extensions {
            writer.write_digest(bundle.theory.declaration_key.0)?;
            writer.write_digest(bundle.theory.content_fingerprint.0)?;
            writer.write_bytes(extension_semantic_bytes(bundle))?;
        }
    }
    if !monoids.is_empty() {
        writer.write_u16(0x1401)?;
        writer.write_len(monoids.len())?;
        for bundle in monoids {
            writer.write_digest(bundle.model.declaration_key.0)?;
            writer.write_digest(bundle.model.content_fingerprint.0)?;
            writer.write_bytes(&bundle.canonical_bundle_bytes)?;
        }
    }
    Ok(StableMasterGraphRoot(algorithm.digest(writer.as_bytes())))
}

fn encode_id_index<K>(
    index: &BTreeMap<K, Box<[DeclarationId]>>,
    writer: &mut CanonicalWriter,
    mut encode_key: impl FnMut(&K, &mut CanonicalWriter) -> Result<(), CanonicalEncodingError>,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(index.len())?;
    for (key, ids) in index {
        encode_key(key, writer)?;
        writer.write_len(ids.len())?;
        for id in ids {
            writer.write_u32(id.0)?;
        }
    }
    Ok(())
}

fn encode_indexes(
    indexes: &StableSnapshotIndexes,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    encode_id_index(&indexes.declarations_by_digest, writer, |key, writer| {
        writer.write_digest(*key)
    })?;
    encode_id_index(&indexes.content_by_digest, writer, |key, writer| {
        writer.write_digest(*key)
    })?;
    encode_id_index(&indexes.dependents_by_declaration, writer, |key, writer| {
        writer.write_digest(key.0)
    })
}

fn decode_id_index<K: Ord>(
    reader: &mut CanonicalReader<'_>,
    mut decode_key: impl FnMut(&mut CanonicalReader<'_>) -> Result<K, CanonicalEncodingError>,
) -> Result<BTreeMap<K, Box<[DeclarationId]>>, CanonicalEncodingError> {
    let count = reader.read_len()?;
    let mut output = BTreeMap::new();
    for _ in 0..count {
        let key = decode_key(reader)?;
        let id_count = reader.read_len()?;
        let mut ids = Vec::with_capacity(id_count);
        for _ in 0..id_count {
            ids.push(DeclarationId(reader.read_u32()?));
        }
        output.insert(key, ids.into_boxed_slice());
    }
    Ok(output)
}

fn decode_indexes(
    reader: &mut CanonicalReader<'_>,
) -> Result<StableSnapshotIndexes, CanonicalEncodingError> {
    Ok(StableSnapshotIndexes {
        declarations_by_digest: decode_id_index(reader, |reader| reader.read_digest())?,
        content_by_digest: decode_id_index(reader, |reader| reader.read_digest())?,
        dependents_by_declaration: decode_id_index(reader, |reader| {
            Ok(StableDeclarationKey(reader.read_digest()?))
        })?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{StableDigestAlgorithm, StableHashAlgorithm};
    use crate::identity::{
        NormalizedGroupMember, SemanticDeclarationDomain, StableSourceArtifactKey, StructuredName,
    };

    fn input(name: &str, payload: u8) -> DeclarationRecordInput {
        DeclarationRecordInput {
            domain: SemanticDeclarationDomain::Fixture,
            source_artifact: StableSourceArtifactKey(StableDigest([payload; 32])),
            qualified_name: StructuredName::from_strings(["Fixture", name]),
            content: SemanticContent::Atom {
                semantic_tag: 1,
                payload: vec![payload].into_boxed_slice(),
            },
            dependencies: Box::new([]),
        }
    }

    #[test]
    fn insertion_order_and_local_ids_do_not_change_root() {
        let limits = IdentityLimits::default();
        let left =
            MasterGraphSnapshot::build(&[input("a", 1), input("b", 2)], &[], limits).unwrap();
        let right =
            MasterGraphSnapshot::build(&[input("b", 2), input("a", 1)], &[], limits).unwrap();
        assert_eq!(left.semantic_root, right.semantic_root);
        assert_eq!(
            left.to_canonical_bytes(limits).unwrap(),
            right.to_canonical_bytes(limits).unwrap()
        );
    }

    #[test]
    fn declaration_identity_and_content_identity_are_distinct() {
        let limits = IdentityLimits::default();
        let left = MasterGraphSnapshot::build(&[input("source_a", 7)], &[], limits).unwrap();
        let right = MasterGraphSnapshot::build(&[input("source_b", 7)], &[], limits).unwrap();
        assert_eq!(
            left.declarations[0].content_fingerprint,
            right.declarations[0].content_fingerprint
        );
        assert_ne!(
            left.declarations[0].declaration_key,
            right.declarations[0].declaration_key
        );
    }

    #[test]
    fn snapshots_are_never_silently_reinterpreted() {
        assert_eq!(
            assess_snapshot_compatibility(
                crate::canonical::SCHEMA_MAJOR,
                crate::canonical::SCHEMA_MINOR,
                StableNormalizationContractId::MASTERGRAPH_V1_2,
            ),
            SnapshotCompatibility::Exact
        );
        assert_eq!(
            assess_snapshot_compatibility(
                crate::canonical::SCHEMA_MAJOR,
                crate::canonical::SCHEMA_MINOR + 1,
                StableNormalizationContractId::MASTERGRAPH_V1_2,
            ),
            SnapshotCompatibility::RequiresExplicitMigration
        );
        assert_eq!(
            assess_snapshot_compatibility(
                crate::canonical::SCHEMA_MAJOR + 1,
                0,
                StableNormalizationContractId::MASTERGRAPH_V1_2,
            ),
            SnapshotCompatibility::Unsupported
        );
    }

    #[test]
    fn artifact_round_trip_is_exact() {
        let limits = IdentityLimits::default();
        let snapshot = MasterGraphSnapshot::build(&[input("a", 1)], &[], limits).unwrap();
        let bytes = snapshot.to_canonical_bytes(limits).unwrap();
        let decoded = MasterGraphSnapshot::from_canonical_bytes(&bytes, limits).unwrap();
        assert_eq!(decoded, snapshot);
        assert_eq!(decoded.to_canonical_bytes(limits).unwrap(), bytes);
    }

    #[test]
    fn one_byte_semantic_mutation_changes_root() {
        let limits = IdentityLimits::default();
        assert_ne!(
            MasterGraphSnapshot::build(&[input("a", 1)], &[], limits)
                .unwrap()
                .semantic_root,
            MasterGraphSnapshot::build(&[input("a", 2)], &[], limits)
                .unwrap()
                .semantic_root
        );
    }

    #[test]
    fn tampered_index_is_rejected() {
        let limits = IdentityLimits::default();
        let mut snapshot = MasterGraphSnapshot::build(&[input("a", 1)], &[], limits).unwrap();
        snapshot.indexes.declarations_by_digest.clear();
        assert_eq!(
            snapshot.validate(limits),
            Err(SnapshotValidationError::DeclarationIndexMismatch)
        );
    }

    #[test]
    fn tampered_group_member_key_is_rejected() {
        let limits = IdentityLimits::default();
        let group = NormalizedDeclarationGroup {
            source_artifact: StableSourceArtifactKey(StableDigest([4; 32])),
            qualified_name: StructuredName::from_strings(["Fixture", "Cycle"]),
            members: vec![NormalizedGroupMember {
                canonical_ordinal: 0,
                display_name: Some("member".into()),
                content: SemanticContent::Atom {
                    semantic_tag: 1,
                    payload: vec![1].into_boxed_slice(),
                },
                references: Box::new([]),
            }]
            .into_boxed_slice(),
        };
        let mut snapshot = MasterGraphSnapshot::build(&[], &[group], limits).unwrap();
        snapshot.declaration_groups[0].member_keys[0] = StableDeclarationKey(StableDigest([8; 32]));
        assert!(matches!(
            snapshot.validate(limits),
            Err(SnapshotValidationError::GroupMemberKeyMismatch { .. })
        ));
    }

    #[test]
    fn extending_with_identical_evidence_is_idempotent() {
        let limits = IdentityLimits::default();
        let snapshot = MasterGraphSnapshot::build(&[input("a", 1)], &[], limits).unwrap();
        let extended = snapshot.extend(&[input("a", 1)], &[], limits).unwrap();
        assert_eq!(snapshot.semantic_root, extended.semantic_root);
        assert_eq!(snapshot.declarations, extended.declarations);
    }

    struct CollidingHash;

    impl StableDigestAlgorithm for CollidingHash {
        fn identity(&self) -> StableHashAlgorithm {
            StableHashAlgorithm::Sha256V1
        }

        fn digest(&self, _canonical_bytes: &[u8]) -> StableDigest {
            StableDigest([7; 32])
        }
    }

    #[test]
    fn digest_collision_with_different_bytes_fails_closed() {
        let error = MasterGraphSnapshot::build_with_algorithm(
            &[input("a", 1), input("b", 2)],
            &[],
            IdentityLimits::default(),
            &CollidingHash,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            SnapshotValidationError::StableHashCollision { .. }
        ));
    }
}
