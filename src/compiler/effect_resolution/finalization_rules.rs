//! Frozen EA-4-A policy shared by the private V4 and V5 adapters.
//! These rules carry no predecessor, identity bytes, or source ownership.
use crate::compiler::effect_audit::{
    OperationalSummary, OrderedFailureExpr, ResourceObservationExpr, SemanticEffectExpr,
};
use crate::compiler::effect_preparation::OperationalBoundClaimOriginKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum OriginClass {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract,
    ImportedVerifiedContract,
    ExplicitAdmission,
}

impl OriginClass {
    pub(crate) const ALL: [Self; 5] = [
        Self::DeclaredProtocolContract,
        Self::VerifiedCertificate,
        Self::TrustedPrimitiveContract,
        Self::ImportedVerifiedContract,
        Self::ExplicitAdmission,
    ];

    pub(crate) fn from_kind(kind: OperationalBoundClaimOriginKind) -> Self {
        match kind {
            OperationalBoundClaimOriginKind::DeclaredProtocolContract => {
                Self::DeclaredProtocolContract
            }
            OperationalBoundClaimOriginKind::VerifiedCertificate => Self::VerifiedCertificate,
            OperationalBoundClaimOriginKind::TrustedPrimitiveContract(_) => {
                Self::TrustedPrimitiveContract
            }
            OperationalBoundClaimOriginKind::ImportedVerifiedContract => {
                Self::ImportedVerifiedContract
            }
            OperationalBoundClaimOriginKind::ExplicitAdmission => Self::ExplicitAdmission,
        }
    }

    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::DeclaredProtocolContract => 0x01,
            Self::VerifiedCertificate => 0x02,
            Self::TrustedPrimitiveContract => 0x03,
            Self::ImportedVerifiedContract => 0x04,
            Self::ExplicitAdmission => 0x05,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProducerReachability {
    ReachableNamedProductionInsertion,
    UnreachableInFrozenProduction,
    UnreachableAsNewProducer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OriginVerifierAvailability {
    UnsupportedNoDeclarationWitness,
    UnsupportedNoCertificatePayloadOrChecker,
    UnsupportedNoPrimitiveToProtocolDeclarationBridge,
    UnsupportedPreservationIsNotTruth,
    UnsupportedNoAdmissionPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum V1ClaimShape {
    ExactOrPartiallyExactV1Claim,
    ComponentInsensitiveV1Claim,
}

impl V1ClaimShape {
    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::ExactOrPartiallyExactV1Claim => 0x01,
            Self::ComponentInsensitiveV1Claim => 0x02,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Ea4aResource {
    OriginPolicyRecords,
    OriginRegistryCanonicalBytes,
    ProducerCensusRecords,
    DeclarationsVisited,
    UsesVisited,
    DeclarationUseRelationWork,
    MaximalUnknownObservations,
    UnusedDeclarationRecords,
    ClaimClassifications,
    StagedPolicyRecords,
    InapplicabilityProofWork,
    PrimitiveFactReconstructionWork,
    IndependentReconstructionWork,
    AggregateWork,
}

impl Ea4aResource {
    pub(crate) const ALL: [Self; 14] = [
        Self::OriginPolicyRecords,
        Self::OriginRegistryCanonicalBytes,
        Self::ProducerCensusRecords,
        Self::DeclarationsVisited,
        Self::UsesVisited,
        Self::DeclarationUseRelationWork,
        Self::MaximalUnknownObservations,
        Self::UnusedDeclarationRecords,
        Self::ClaimClassifications,
        Self::StagedPolicyRecords,
        Self::InapplicabilityProofWork,
        Self::PrimitiveFactReconstructionWork,
        Self::IndependentReconstructionWork,
        Self::AggregateWork,
    ];

    pub(crate) fn index(self) -> usize {
        match self {
            Self::OriginPolicyRecords => 0,
            Self::OriginRegistryCanonicalBytes => 1,
            Self::ProducerCensusRecords => 2,
            Self::DeclarationsVisited => 3,
            Self::UsesVisited => 4,
            Self::DeclarationUseRelationWork => 5,
            Self::MaximalUnknownObservations => 6,
            Self::UnusedDeclarationRecords => 7,
            Self::ClaimClassifications => 8,
            Self::StagedPolicyRecords => 9,
            Self::InapplicabilityProofWork => 10,
            Self::PrimitiveFactReconstructionWork => 11,
            Self::IndependentReconstructionWork => 12,
            Self::AggregateWork => 13,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ea4aBudgets {
    pub(crate) limits: [usize; 14],
}

impl Default for Ea4aBudgets {
    fn default() -> Self {
        Self {
            limits: [
                5,
                1 << 20,
                5,
                65_536,
                262_144,
                2_097_152,
                262_144,
                65_536,
                65_536,
                262_144,
                1_048_576,
                1_048_576,
                128 * 1024 * 1024,
                256 * 1024 * 1024,
            ],
        }
    }
}

impl Ea4aBudgets {
    pub(crate) fn limit(self, resource: Ea4aResource) -> usize {
        self.limits[resource.index()]
    }

    #[cfg(test)]
    pub(crate) fn with_limit(mut self, resource: Ea4aResource, limit: usize) -> Self {
        self.limits[resource.index()] = limit;
        self
    }
}

pub(crate) fn policy_for_origin(
    origin: OriginClass,
) -> (ProducerReachability, OriginVerifierAvailability) {
    match origin {
        OriginClass::DeclaredProtocolContract => (
            ProducerReachability::ReachableNamedProductionInsertion,
            OriginVerifierAvailability::UnsupportedNoDeclarationWitness,
        ),
        OriginClass::VerifiedCertificate => (
            ProducerReachability::UnreachableInFrozenProduction,
            OriginVerifierAvailability::UnsupportedNoCertificatePayloadOrChecker,
        ),
        OriginClass::TrustedPrimitiveContract => (
            ProducerReachability::UnreachableInFrozenProduction,
            OriginVerifierAvailability::UnsupportedNoPrimitiveToProtocolDeclarationBridge,
        ),
        OriginClass::ImportedVerifiedContract => (
            ProducerReachability::UnreachableAsNewProducer,
            OriginVerifierAvailability::UnsupportedPreservationIsNotTruth,
        ),
        OriginClass::ExplicitAdmission => (
            ProducerReachability::UnreachableInFrozenProduction,
            OriginVerifierAvailability::UnsupportedNoAdmissionPolicy,
        ),
    }
}

pub(crate) fn classify_claim(claim: &OperationalSummary) -> V1ClaimShape {
    if matches!(claim.effects, SemanticEffectExpr::UnknownOrdered)
        && matches!(
            claim.failure.ordered_failures,
            OrderedFailureExpr::UnknownOrdered
        )
        && matches!(claim.resources, ResourceObservationExpr::UnknownOrdered)
    {
        V1ClaimShape::ComponentInsensitiveV1Claim
    } else {
        V1ClaimShape::ExactOrPartiallyExactV1Claim
    }
}

pub(crate) fn producer_tag(value: ProducerReachability) -> u8 {
    match value {
        ProducerReachability::ReachableNamedProductionInsertion => 0x01,
        ProducerReachability::UnreachableInFrozenProduction => 0x02,
        ProducerReachability::UnreachableAsNewProducer => 0x03,
    }
}

pub(crate) fn verifier_tag(value: OriginVerifierAvailability) -> u8 {
    match value {
        OriginVerifierAvailability::UnsupportedNoDeclarationWitness => 0x01,
        OriginVerifierAvailability::UnsupportedNoCertificatePayloadOrChecker => 0x02,
        OriginVerifierAvailability::UnsupportedNoPrimitiveToProtocolDeclarationBridge => 0x03,
        OriginVerifierAvailability::UnsupportedPreservationIsNotTruth => 0x04,
        OriginVerifierAvailability::UnsupportedNoAdmissionPolicy => 0x05,
    }
}
