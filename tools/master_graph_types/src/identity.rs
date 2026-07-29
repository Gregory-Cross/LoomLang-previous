//! Stable semantic identities and normalized recursive declaration groups.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalEncodingLimits, CanonicalWriter, Sha256V1,
    StableDigest, StableDigestAlgorithm, StableNormalizationContractId,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub u32);
    };
}

typed_id!(DeclarationId);
typed_id!(DeclarationGroupId);

macro_rules! stable_digest_type {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub StableDigest);

        impl $name {
            pub fn hexadecimal(self) -> String {
                self.0.hexadecimal()
            }
        }
    };
}

stable_digest_type!(StableSourceArtifactKey);
stable_digest_type!(StableDeclarationKey);
stable_digest_type!(StableSemanticContentFingerprint);
stable_digest_type!(StableDeclarationGroupKey);
stable_digest_type!(StableMasterGraphRoot);
stable_digest_type!(StableSnapshotByteHash);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StructuredNameSegment {
    String(Box<str>),
    Numeric(u64),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StructuredName {
    pub segments: Box<[StructuredNameSegment]>,
}

impl StructuredName {
    pub fn new(segments: impl IntoIterator<Item = StructuredNameSegment>) -> Self {
        Self {
            segments: segments.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        }
    }

    pub fn from_strings(segments: impl IntoIterator<Item = impl Into<Box<str>>>) -> Self {
        Self::new(
            segments
                .into_iter()
                .map(|segment| StructuredNameSegment::String(segment.into())),
        )
    }

    pub(crate) fn encode(
        &self,
        writer: &mut CanonicalWriter,
    ) -> Result<(), CanonicalEncodingError> {
        writer.write_len(self.segments.len())?;
        for segment in &self.segments {
            match segment {
                StructuredNameSegment::String(value) => {
                    writer.write_u16(1)?;
                    writer.write_str(value)?;
                }
                StructuredNameSegment::Numeric(value) => {
                    writer.write_u16(2)?;
                    writer.write_u64(*value)?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceArtifactIdentity {
    pub ecosystem: Box<str>,
    pub package_name: Box<str>,
    pub package_version: Box<str>,
    pub module_name: StructuredName,
    pub source_content_hash: StableDigest,
    pub producer_version: Box<str>,
    pub environment_fingerprint: StableDigest,
}

impl SourceArtifactIdentity {
    fn encode(&self, writer: &mut CanonicalWriter) -> Result<(), CanonicalEncodingError> {
        writer.write_str(&self.ecosystem)?;
        writer.write_str(&self.package_name)?;
        writer.write_str(&self.package_version)?;
        self.module_name.encode(writer)?;
        writer.write_digest(self.source_content_hash)?;
        writer.write_str(&self.producer_version)?;
        writer.write_digest(self.environment_fingerprint)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum SemanticDeclarationDomain {
    Fixture = 1,
    ValueSpace = 2,
    Morphism = 3,
    Proposition = 4,
    DeclarationGroup = 5,
    AlgebraicTheory = 6,
    AlgebraicModel = 7,
    Evidence = 8,
    TheoryMorphism = 9,
}

impl SemanticDeclarationDomain {
    const fn tag(self) -> u16 {
        self as u16
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TermExpr {
    BoundVariable(u32),
    ExternalConstant(StableDeclarationKey),
    Apply {
        function: StableDeclarationKey,
        arguments: Box<[TermExpr]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropositionExpr {
    True,
    False,
    Predicate {
        relation: StableDeclarationKey,
        arguments: Box<[TermExpr]>,
    },
    Equal {
        left: TermExpr,
        right: TermExpr,
    },
    And {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    Or {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    Implies {
        premise: Box<PropositionExpr>,
        conclusion: Box<PropositionExpr>,
    },
    Iff {
        left: Box<PropositionExpr>,
        right: Box<PropositionExpr>,
    },
    ForAll {
        binder_display_names: Box<[Box<str>]>,
        body: Box<PropositionExpr>,
    },
    Exists {
        binder_display_names: Box<[Box<str>]>,
        body: Box<PropositionExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticContent {
    Atom {
        semantic_tag: u16,
        payload: Box<[u8]>,
    },
    Proposition(PropositionExpr),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityLimits {
    pub encoding: CanonicalEncodingLimits,
    pub maximum_expression_depth: u32,
}

impl Default for IdentityLimits {
    fn default() -> Self {
        Self {
            encoding: CanonicalEncodingLimits::default(),
            maximum_expression_depth: 1024,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StableIdentityError {
    Encoding(CanonicalEncodingError),
    ExpressionDepthExceeded { maximum: u32 },
    UnboundVariable { index: u32, binder_depth: u32 },
    BinderDepthOverflow,
    DuplicateMemberOrdinal(u32),
    NonDenseMemberOrdinals,
    UnknownInternalMemberOrdinal(u32),
    StableHashCollision { digest: StableDigest },
}

impl fmt::Display for StableIdentityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for StableIdentityError {}

impl From<CanonicalEncodingError> for StableIdentityError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedIdentity<T> {
    pub identity: T,
    pub canonical_bytes: Box<[u8]>,
}

pub fn source_artifact_key(
    artifact: &SourceArtifactIdentity,
    limits: IdentityLimits,
) -> Result<ComputedIdentity<StableSourceArtifactKey>, StableIdentityError> {
    source_artifact_key_with(artifact, limits, &Sha256V1)
}

pub(crate) fn source_artifact_key_with(
    artifact: &SourceArtifactIdentity,
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<ComputedIdentity<StableSourceArtifactKey>, StableIdentityError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::SourceArtifact,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    artifact.encode(&mut writer)?;
    let bytes = writer.into_bytes().into_boxed_slice();
    Ok(ComputedIdentity {
        identity: StableSourceArtifactKey(algorithm.digest(&bytes)),
        canonical_bytes: bytes,
    })
}

pub fn content_fingerprint(
    content: &SemanticContent,
    limits: IdentityLimits,
) -> Result<ComputedIdentity<StableSemanticContentFingerprint>, StableIdentityError> {
    content_fingerprint_with(content, limits, &Sha256V1)
}

pub(crate) fn content_fingerprint_with(
    content: &SemanticContent,
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<ComputedIdentity<StableSemanticContentFingerprint>, StableIdentityError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::SemanticContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    encode_content(content, &mut writer, limits, 0)?;
    let bytes = writer.into_bytes().into_boxed_slice();
    Ok(ComputedIdentity {
        identity: StableSemanticContentFingerprint(algorithm.digest(&bytes)),
        canonical_bytes: bytes,
    })
}

fn encode_content(
    content: &SemanticContent,
    writer: &mut CanonicalWriter,
    limits: IdentityLimits,
    depth: u32,
) -> Result<(), StableIdentityError> {
    match content {
        SemanticContent::Atom {
            semantic_tag,
            payload,
        } => {
            writer.write_u16(1)?;
            writer.write_u16(*semantic_tag)?;
            writer.write_bytes(payload)?;
        }
        SemanticContent::Proposition(expression) => {
            writer.write_u16(2)?;
            encode_proposition(expression, writer, limits, depth, 0)?;
        }
    }
    Ok(())
}

fn next_depth(depth: u32, limits: IdentityLimits) -> Result<u32, StableIdentityError> {
    let next = depth
        .checked_add(1)
        .ok_or(StableIdentityError::BinderDepthOverflow)?;
    if next > limits.maximum_expression_depth {
        return Err(StableIdentityError::ExpressionDepthExceeded {
            maximum: limits.maximum_expression_depth,
        });
    }
    Ok(next)
}

fn encode_term(
    term: &TermExpr,
    writer: &mut CanonicalWriter,
    limits: IdentityLimits,
    depth: u32,
    binder_depth: u32,
) -> Result<(), StableIdentityError> {
    let depth = next_depth(depth, limits)?;
    match term {
        TermExpr::BoundVariable(index) => {
            if *index >= binder_depth {
                return Err(StableIdentityError::UnboundVariable {
                    index: *index,
                    binder_depth,
                });
            }
            writer.write_u16(1)?;
            writer.write_u32(*index)?;
        }
        TermExpr::ExternalConstant(key) => {
            writer.write_u16(2)?;
            writer.write_digest(key.0)?;
        }
        TermExpr::Apply {
            function,
            arguments,
        } => {
            writer.write_u16(3)?;
            writer.write_digest(function.0)?;
            writer.write_len(arguments.len())?;
            for argument in arguments {
                encode_term(argument, writer, limits, depth, binder_depth)?;
            }
        }
    }
    Ok(())
}

fn encode_proposition(
    proposition: &PropositionExpr,
    writer: &mut CanonicalWriter,
    limits: IdentityLimits,
    depth: u32,
    binder_depth: u32,
) -> Result<(), StableIdentityError> {
    let depth = next_depth(depth, limits)?;
    match proposition {
        PropositionExpr::True => writer.write_u16(1)?,
        PropositionExpr::False => writer.write_u16(2)?,
        PropositionExpr::Predicate {
            relation,
            arguments,
        } => {
            writer.write_u16(3)?;
            writer.write_digest(relation.0)?;
            writer.write_len(arguments.len())?;
            for argument in arguments {
                encode_term(argument, writer, limits, depth, binder_depth)?;
            }
        }
        PropositionExpr::Equal { left, right } => {
            writer.write_u16(4)?;
            encode_term(left, writer, limits, depth, binder_depth)?;
            encode_term(right, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::And { left, right } => {
            writer.write_u16(5)?;
            encode_proposition(left, writer, limits, depth, binder_depth)?;
            encode_proposition(right, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::Or { left, right } => {
            writer.write_u16(6)?;
            encode_proposition(left, writer, limits, depth, binder_depth)?;
            encode_proposition(right, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            writer.write_u16(7)?;
            encode_proposition(premise, writer, limits, depth, binder_depth)?;
            encode_proposition(conclusion, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::Iff { left, right } => {
            writer.write_u16(8)?;
            encode_proposition(left, writer, limits, depth, binder_depth)?;
            encode_proposition(right, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::ForAll {
            binder_display_names,
            body,
        } => {
            writer.write_u16(9)?;
            writer.write_len(binder_display_names.len())?;
            let added = u32::try_from(binder_display_names.len())
                .map_err(|_| StableIdentityError::BinderDepthOverflow)?;
            let binder_depth = binder_depth
                .checked_add(added)
                .ok_or(StableIdentityError::BinderDepthOverflow)?;
            encode_proposition(body, writer, limits, depth, binder_depth)?;
        }
        PropositionExpr::Exists {
            binder_display_names,
            body,
        } => {
            writer.write_u16(10)?;
            writer.write_len(binder_display_names.len())?;
            let added = u32::try_from(binder_display_names.len())
                .map_err(|_| StableIdentityError::BinderDepthOverflow)?;
            let binder_depth = binder_depth
                .checked_add(added)
                .ok_or(StableIdentityError::BinderDepthOverflow)?;
            encode_proposition(body, writer, limits, depth, binder_depth)?;
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationIdentityInput {
    pub domain: SemanticDeclarationDomain,
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub content_fingerprint: StableSemanticContentFingerprint,
}

pub fn declaration_key(
    input: &DeclarationIdentityInput,
    limits: IdentityLimits,
) -> Result<ComputedIdentity<StableDeclarationKey>, StableIdentityError> {
    declaration_key_with(input, limits, &Sha256V1)
}

pub(crate) fn declaration_key_with(
    input: &DeclarationIdentityInput,
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<ComputedIdentity<StableDeclarationKey>, StableIdentityError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::DeclarationKey,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_u16(input.domain.tag())?;
    writer.write_digest(input.source_artifact.0)?;
    input.qualified_name.encode(&mut writer)?;
    writer.write_digest(input.content_fingerprint.0)?;
    let bytes = writer.into_bytes().into_boxed_slice();
    Ok(ComputedIdentity {
        identity: StableDeclarationKey(algorithm.digest(&bytes)),
        canonical_bytes: bytes,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupReference {
    InternalMember(u32),
    ExternalDeclaration(StableDeclarationKey),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedGroupMember {
    pub canonical_ordinal: u32,
    pub display_name: Option<Box<str>>,
    pub content: SemanticContent,
    pub references: Box<[GroupReference]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedDeclarationGroup {
    pub source_artifact: StableSourceArtifactKey,
    pub qualified_name: StructuredName,
    pub members: Box<[NormalizedGroupMember]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedDeclarationGroup {
    pub key: StableDeclarationGroupKey,
    pub member_keys: Box<[StableDeclarationKey]>,
    pub canonical_bytes: Box<[u8]>,
}

pub fn declaration_group_key(
    group: &NormalizedDeclarationGroup,
    limits: IdentityLimits,
) -> Result<ComputedDeclarationGroup, StableIdentityError> {
    declaration_group_key_with(group, limits, &Sha256V1)
}

pub(crate) fn declaration_group_key_with(
    group: &NormalizedDeclarationGroup,
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<ComputedDeclarationGroup, StableIdentityError> {
    let member_count = u32::try_from(group.members.len())
        .map_err(|_| StableIdentityError::NonDenseMemberOrdinals)?;
    let ordinals: BTreeSet<_> = group
        .members
        .iter()
        .map(|member| member.canonical_ordinal)
        .collect();
    if ordinals.len() != group.members.len() {
        let mut seen = BTreeSet::new();
        let duplicate = group
            .members
            .iter()
            .map(|member| member.canonical_ordinal)
            .find(|ordinal| !seen.insert(*ordinal))
            .unwrap_or(0);
        return Err(StableIdentityError::DuplicateMemberOrdinal(duplicate));
    }
    if ordinals.iter().copied().ne(0..member_count) {
        return Err(StableIdentityError::NonDenseMemberOrdinals);
    }
    for reference in group.members.iter().flat_map(|member| &member.references) {
        if let GroupReference::InternalMember(ordinal) = reference
            && *ordinal >= member_count
        {
            return Err(StableIdentityError::UnknownInternalMemberOrdinal(*ordinal));
        }
    }

    let mut members: Vec<_> = group.members.iter().collect();
    members.sort_unstable_by_key(|member| member.canonical_ordinal);
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::DeclarationGroup,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(group.source_artifact.0)?;
    group.qualified_name.encode(&mut writer)?;
    writer.write_len(members.len())?;
    for member in &members {
        writer.write_u32(member.canonical_ordinal)?;
        encode_content(&member.content, &mut writer, limits, 0)?;
        writer.write_len(member.references.len())?;
        for reference in &member.references {
            match reference {
                GroupReference::InternalMember(ordinal) => {
                    writer.write_u16(1)?;
                    writer.write_u32(*ordinal)?;
                }
                GroupReference::ExternalDeclaration(key) => {
                    writer.write_u16(2)?;
                    writer.write_digest(key.0)?;
                }
            }
        }
    }
    let canonical_bytes = writer.into_bytes().into_boxed_slice();
    let key = StableDeclarationGroupKey(algorithm.digest(&canonical_bytes));
    let mut member_keys = Vec::with_capacity(members.len());
    for member in members {
        member_keys.push(declaration_group_member_key_with(
            key,
            member.canonical_ordinal,
            limits,
            algorithm,
        )?);
    }
    Ok(ComputedDeclarationGroup {
        key,
        member_keys: member_keys.into_boxed_slice(),
        canonical_bytes,
    })
}

pub(crate) fn declaration_group_member_key_with(
    group: StableDeclarationGroupKey,
    canonical_ordinal: u32,
    limits: IdentityLimits,
    algorithm: &dyn StableDigestAlgorithm,
) -> Result<StableDeclarationKey, StableIdentityError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::DeclarationGroupMember,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(group.0)?;
    writer.write_u32(canonical_ordinal)?;
    Ok(StableDeclarationKey(algorithm.digest(writer.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_key(byte: u8) -> StableDeclarationKey {
        StableDeclarationKey(StableDigest([byte; 32]))
    }

    fn atom(tag: u16) -> SemanticContent {
        SemanticContent::Atom {
            semantic_tag: tag,
            payload: vec![tag as u8].into_boxed_slice(),
        }
    }

    #[test]
    fn alpha_renaming_does_not_change_proposition_content() {
        let build = |name: &str| {
            SemanticContent::Proposition(PropositionExpr::ForAll {
                binder_display_names: vec![Box::<str>::from(name)].into_boxed_slice(),
                body: Box::new(PropositionExpr::Equal {
                    left: TermExpr::BoundVariable(0),
                    right: TermExpr::BoundVariable(0),
                }),
            })
        };
        assert_eq!(
            content_fingerprint(&build("a"), IdentityLimits::default())
                .unwrap()
                .identity,
            content_fingerprint(&build("x"), IdentityLimits::default())
                .unwrap()
                .identity
        );
    }

    #[test]
    fn unbound_de_bruijn_index_is_rejected() {
        let content = SemanticContent::Proposition(PropositionExpr::Equal {
            left: TermExpr::BoundVariable(0),
            right: TermExpr::BoundVariable(0),
        });
        assert!(matches!(
            content_fingerprint(&content, IdentityLimits::default()),
            Err(StableIdentityError::UnboundVariable { .. })
        ));
    }

    #[test]
    fn structured_numeric_and_string_names_are_distinct() {
        let string = StructuredName::new([StructuredNameSegment::String("17".into())]);
        let numeric = StructuredName::new([StructuredNameSegment::Numeric(17)]);
        assert_ne!(string, numeric);
    }

    #[test]
    fn group_insertion_order_does_not_change_canonical_identity() {
        let source = StableSourceArtifactKey(StableDigest([3; 32]));
        let left = NormalizedGroupMember {
            canonical_ordinal: 0,
            display_name: Some("a".into()),
            content: atom(1),
            references: vec![GroupReference::InternalMember(1)].into_boxed_slice(),
        };
        let right = NormalizedGroupMember {
            canonical_ordinal: 1,
            display_name: Some("b".into()),
            content: atom(1),
            references: vec![GroupReference::InternalMember(0)].into_boxed_slice(),
        };
        let group = |members: Vec<NormalizedGroupMember>| NormalizedDeclarationGroup {
            source_artifact: source,
            qualified_name: StructuredName::from_strings(["Fixture", "Cycle"]),
            members: members.into_boxed_slice(),
        };
        let first = declaration_group_key(
            &group(vec![left.clone(), right.clone()]),
            IdentityLimits::default(),
        )
        .unwrap();
        let reversed = declaration_group_key(
            &group(vec![right.clone(), left.clone()]),
            IdentityLimits::default(),
        )
        .unwrap();
        assert_eq!(first.key, reversed.key);
        assert_eq!(first.canonical_bytes, reversed.canonical_bytes);

        let changed = declaration_group_key(
            &group(vec![
                NormalizedGroupMember {
                    canonical_ordinal: 1,
                    ..left
                },
                NormalizedGroupMember {
                    canonical_ordinal: 0,
                    ..right
                },
            ]),
            IdentityLimits::default(),
        )
        .unwrap();
        assert_ne!(first.key, changed.key);
    }

    #[test]
    fn changing_external_dependency_changes_group_identity() {
        let build = |dependency| NormalizedDeclarationGroup {
            source_artifact: StableSourceArtifactKey(StableDigest([3; 32])),
            qualified_name: StructuredName::from_strings(["Fixture", "External"]),
            members: vec![NormalizedGroupMember {
                canonical_ordinal: 0,
                display_name: None,
                content: atom(1),
                references: vec![GroupReference::ExternalDeclaration(dependency)]
                    .into_boxed_slice(),
            }]
            .into_boxed_slice(),
        };
        assert_ne!(
            declaration_group_key(&build(fake_key(1)), IdentityLimits::default())
                .unwrap()
                .key,
            declaration_group_key(&build(fake_key(2)), IdentityLimits::default())
                .unwrap()
                .key
        );
    }
}
