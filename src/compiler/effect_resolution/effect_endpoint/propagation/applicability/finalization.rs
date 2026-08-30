//! Private EA-4-A provenance and final-disposition preparation.
//!
//! This module deliberately publishes no compiler typestate. It owns the exact
//! EA-3E artifact, reconstructs policy authority, and stages unsupported
//! outcomes for the future EA-4-C transaction. Completed behavior belongs to
//! EA-4-B and final discharge/publication belongs to EA-4-C.

use super::*;
use crate::compiler::effect_audit::{
    OperationalSummary, OrderedFailureExpr, ResourceObservationExpr, SemanticEffectExpr, Totality,
};
use crate::compiler::effect_preparation::{
    OperationalBoundClaimOriginKind, OperationalBoundProfileV1,
    SealedEa1LocalOperationalSemanticsAuthority,
};
use crate::compiler::effect_resolution::{ResolvedInvocationTarget, ResolvedOperationalExprNode};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

const ORIGIN_REGISTRY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.origin-policy-registry";
const DISPOSITION_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.use-disposition";
const MAXIMAL_UNKNOWN_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.maximal-unknown";
const CLAIM_CLASSIFICATION_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.claim-classification";
const POLICY_OUTCOME_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.policy-outcome";
const READINESS_DOMAIN: &[u8] = b"loom.effect-audit.ea4-a.readiness";
const EA4A_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OriginClass {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract,
    ImportedVerifiedContract,
    ExplicitAdmission,
}

impl OriginClass {
    const ALL: [Self; 5] = [
        Self::DeclaredProtocolContract,
        Self::VerifiedCertificate,
        Self::TrustedPrimitiveContract,
        Self::ImportedVerifiedContract,
        Self::ExplicitAdmission,
    ];

    fn from_kind(kind: OperationalBoundClaimOriginKind) -> Self {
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

    fn tag(self) -> u8 {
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
enum ProducerReachability {
    ReachableNamedProductionInsertion,
    UnreachableInFrozenProduction,
    UnreachableAsNewProducer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OriginVerifierAvailability {
    UnsupportedNoDeclarationWitness,
    UnsupportedNoCertificatePayloadOrChecker,
    UnsupportedNoPrimitiveToProtocolDeclarationBridge,
    UnsupportedPreservationIsNotTruth,
    UnsupportedNoAdmissionPolicy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompletedProfileApplicabilityClass {
    ExactAcyclicOrComponentInsensitiveV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OriginPolicyRecord {
    origin: OriginClass,
    producer: ProducerReachability,
    verifier: OriginVerifierAvailability,
    completed_profile: CompletedProfileApplicabilityClass,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4OriginPolicyRegistry {
    records: Box<[OriginPolicyRecord]>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinalDispositionKind {
    ApplicableCompleteMatched,
    ApplicableKnownCandidateConformance,
    ApplicableOpenProtocolProvenance,
    ProvenInapplicable,
}

impl FinalDispositionKind {
    fn tag(self) -> u8 {
        match self {
            Self::ApplicableCompleteMatched => 0x01,
            Self::ApplicableKnownCandidateConformance => 0x02,
            Self::ApplicableOpenProtocolProvenance => 0x03,
            Self::ProvenInapplicable => 0x04,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4UseDisposition {
    use_id: ExplicitBoundUseId,
    declaration: ExplicitBoundDeclarationId,
    kind: FinalDispositionKind,
    canonical_use_bytes: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DeclarationUsePreimage {
    declaration: ExplicitBoundDeclarationId,
    uses: Box<[ExplicitBoundUseId]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MaximalUnknownObservation {
    stable_coordinate: StableEndpointCoordinate,
    local_protocol: CallableEntrySignatureId,
    canonical_protocol: crate::pcg::callable_topology::CanonicalCallableProtocolIdentity,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4DispositionInventory {
    use_to_declaration: Box<[(ExplicitBoundUseId, ExplicitBoundDeclarationId)]>,
    declaration_preimages: Box<[DeclarationUsePreimage]>,
    dispositions: Box<[Ea4UseDisposition]>,
    maximal_unknown: Box<[MaximalUnknownObservation]>,
    unused_declarations: Box<[ExplicitBoundDeclarationId]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum V1ClaimShape {
    ExactOrPartiallyExactV1Claim,
    ComponentInsensitiveV1Claim,
}

impl V1ClaimShape {
    fn tag(self) -> u8 {
        match self {
            Self::ExactOrPartiallyExactV1Claim => 0x01,
            Self::ComponentInsensitiveV1Claim => 0x02,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4ClaimClassification {
    declaration: ExplicitBoundDeclarationId,
    shape: V1ClaimShape,
    totality: Totality,
    contract_bytes: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4ClaimClassificationTable {
    records: Box<[Ea4ClaimClassification]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ea4PolicyOutcomeKind {
    InapplicabilityValidatedForFinalization {
        proof_bytes: Box<[u8]>,
    },
    AdmissionAuthorityUnavailable {
        origin: OperationalBoundClaimOriginKind,
        pending_core_bytes: Box<[u8]>,
    },
    UnsupportedOrigin {
        origin: OperationalBoundClaimOriginKind,
        completed_profile_check_required: bool,
        pending_core_bytes: Option<Box<[u8]>>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4StagedPolicyOutcome {
    use_id: ExplicitBoundUseId,
    declaration: ExplicitBoundDeclarationId,
    claim_shape: V1ClaimShape,
    outcome: Ea4PolicyOutcomeKind,
    canonical_use_bytes: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4PolicyOutcomeTable {
    records: Box<[Ea4StagedPolicyOutcome]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4aReadinessWitness {
    counts: [usize; 8],
    canonical_bytes: Box<[u8]>,
}

#[derive(Debug, PartialEq, Eq)]
struct Ea4aCoreAuthority {
    origin_registry: Ea4OriginPolicyRegistry,
    disposition_inventory: Ea4DispositionInventory,
    claim_classifications: Ea4ClaimClassificationTable,
    staged_policy_outcomes: Ea4PolicyOutcomeTable,
}

/// Private, owning EA-4-A transaction value. It is not a compiler typestate.
/// It intentionally has no `Clone`, `Default`, serialization, raw-parts, or
/// downstream-consumer API.
#[derive(Debug)]
struct EffectAuditFinalizationSession {
    ea3e: Ea3eReadyOperationalProgram,
    origin_registry: Ea4OriginPolicyRegistry,
    disposition_inventory: Ea4DispositionInventory,
    claim_classifications: Ea4ClaimClassificationTable,
    staged_policy_outcomes: Ea4PolicyOutcomeTable,
    budgets: Ea4aBudgets,
    usage: Ea4aUsage,
    readiness: Ea4aReadinessWitness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ea4aResource {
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
    const ALL: [Self; 14] = [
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

    fn index(self) -> usize {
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
struct Ea4aBudgets {
    limits: [usize; 14],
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
    fn limit(self, resource: Ea4aResource) -> usize {
        self.limits[resource.index()]
    }

    #[cfg(test)]
    fn with_limit(mut self, resource: Ea4aResource, limit: usize) -> Self {
        self.limits[resource.index()] = limit;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4aUsage {
    values: BTreeMap<Ea4aResource, usize>,
}

#[derive(Clone, Debug)]
struct Ea4aMeter {
    budgets: Ea4aBudgets,
    usage: Ea4aUsage,
}

impl Ea4aMeter {
    fn new(budgets: Ea4aBudgets) -> Self {
        Self {
            budgets,
            usage: Ea4aUsage {
                values: BTreeMap::new(),
            },
        }
    }

    fn charge(&mut self, resource: Ea4aResource, amount: usize) -> Result<(), Ea4aError> {
        let attempted = self
            .usage
            .values
            .get(&resource)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(Ea4aError::BudgetArithmeticOverflow(resource))?;
        if attempted > self.budgets.limit(resource) {
            return Err(Ea4aError::BudgetExceeded {
                resource,
                budget: self.budgets.limit(resource),
                attempted,
            });
        }
        if resource != Ea4aResource::AggregateWork {
            let aggregate = self
                .usage
                .values
                .get(&Ea4aResource::AggregateWork)
                .copied()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or(Ea4aError::BudgetArithmeticOverflow(
                    Ea4aResource::AggregateWork,
                ))?;
            if aggregate > self.budgets.limit(Ea4aResource::AggregateWork) {
                return Err(Ea4aError::BudgetExceeded {
                    resource: Ea4aResource::AggregateWork,
                    budget: self.budgets.limit(Ea4aResource::AggregateWork),
                    attempted: aggregate,
                });
            }
            self.usage
                .values
                .insert(Ea4aResource::AggregateWork, aggregate);
        }
        self.usage.values.insert(resource, attempted);
        Ok(())
    }

    fn aggregate(&self) -> usize {
        self.usage
            .values
            .get(&Ea4aResource::AggregateWork)
            .copied()
            .unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ea4aFailureStage {
    Ea3eInputValidation,
    OriginRegistryConstruction,
    ProducerCensusValidation,
    DeclarationInventory,
    UseInventory,
    DeclarationUseRelation,
    ClaimClassification,
    FirstStagedClosedPolicy,
    FirstStagedOpenPolicy,
    FirstInapplicabilityValidation,
    PrimitiveFactReconstruction,
    ReadinessReconstruction,
    IndependentValidation,
    PrivateFinalSealing,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum Ea4aError {
    #[error("EA-4-A retained EA-3E source authority is inconsistent")]
    Ea3eSourceAuthorityMismatch,
    #[error("EA-4-A origin registry is incomplete or noncanonical")]
    OriginRegistryMismatch,
    #[error("EA-4-A frozen producer census changed")]
    ProducerCensusMismatch,
    #[error("EA-4-A declaration/use inventory is incomplete or contradictory")]
    DispositionInventoryMismatch,
    #[error("EA-4-A claim classification contradicts retained V1 bytes")]
    ClaimClassificationMismatch,
    #[error("EA-4-A staged policy outcomes are incomplete or noncanonical")]
    PolicyOutcomeMismatch,
    #[error("EA-4-A inapplicability groundwork does not match EA-3E proof authority")]
    InapplicabilityProofMismatch,
    #[error("EA-4-A primitive registry or local fact authority is inconsistent")]
    PrimitiveFactAuthorityMismatch,
    #[error("EA-4-A matching digest names unequal canonical bytes")]
    CanonicalDigestCollision,
    #[error("EA-4-A canonical encoding arithmetic overflow")]
    CanonicalEncodingOverflow,
    #[error("EA-4-A failure injected after {0:?}")]
    InjectedFailure(Ea4aFailureStage),
    #[error("EA-4-A {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: Ea4aResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-4-A {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(Ea4aResource),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrimitiveFactCheck {
    primitive: PrimitiveId,
    registry_bytes: Box<[u8]>,
    observed: OperationalSummary,
}

fn prepare_ea4a(
    ea3e: Ea3eReadyOperationalProgram,
    budgets: Ea4aBudgets,
    injected: Option<Ea4aFailureStage>,
) -> Result<EffectAuditFinalizationSession, Ea4aError> {
    validate_ea3e(&ea3e)?;
    fail_after(injected, Ea4aFailureStage::Ea3eInputValidation)?;
    let mut meter = Ea4aMeter::new(budgets);
    let core = derive_core(&ea3e, &mut meter, injected)?;
    let mut independent_meter = Ea4aMeter::new(budgets);
    let independent = derive_core(&ea3e, &mut independent_meter, None)?;
    ensure_registry_digest_bytes_agree(&core.origin_registry, &independent.origin_registry)?;
    if core != independent {
        return Err(Ea4aError::PolicyOutcomeMismatch);
    }
    meter.charge(
        Ea4aResource::IndependentReconstructionWork,
        independent_meter.aggregate(),
    )?;
    fail_after(injected, Ea4aFailureStage::IndependentValidation)?;
    let readiness = reconstruct_readiness(&ea3e, &core, &mut meter)?;
    fail_after(injected, Ea4aFailureStage::ReadinessReconstruction)?;
    let Ea4aCoreAuthority {
        origin_registry,
        disposition_inventory,
        claim_classifications,
        staged_policy_outcomes,
    } = core;
    let session = EffectAuditFinalizationSession {
        ea3e,
        origin_registry,
        disposition_inventory,
        claim_classifications,
        staged_policy_outcomes,
        budgets,
        usage: meter.usage,
        readiness,
    };
    fail_after(injected, Ea4aFailureStage::PrivateFinalSealing)?;
    Ok(session)
}

fn validate_ea3e(ea3e: &Ea3eReadyOperationalProgram) -> Result<(), Ea4aError> {
    ea3e.propagation
        .validate_private(true)
        .map_err(|_| Ea4aError::Ea3eSourceAuthorityMismatch)?;
    let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
    let reconstructed = reconstruct_c(&ea3e.propagation, &mut meter, None, true)
        .map_err(|_| Ea4aError::Ea3eSourceAuthorityMismatch)?;
    let readiness =
        super::reconstruct_readiness(&ea3e.propagation, &reconstructed, &mut meter, true)
            .map_err(|_| Ea4aError::Ea3eSourceAuthorityMismatch)?;
    if reconstructed.declarations != ea3e.bound_declarations
        || reconstructed.uses != ea3e.bound_uses
        || reconstructed.decisions != ea3e.bound_use_decisions
        || reconstructed.pending != ea3e.applicable_pending_obligations
        || reconstructed.inapplicable != ea3e.inapplicable_uses
        || reconstructed.complete_matches != ea3e.complete_matches
        || reconstructed.unused_declarations != ea3e.unused_declarations
        || readiness != ea3e.readiness
    {
        return Err(Ea4aError::Ea3eSourceAuthorityMismatch);
    }
    Ok(())
}

fn derive_core(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4aMeter,
    injected: Option<Ea4aFailureStage>,
) -> Result<Ea4aCoreAuthority, Ea4aError> {
    let origin_registry = reconstruct_origin_registry(meter)?;
    fail_after(injected, Ea4aFailureStage::OriginRegistryConstruction)?;
    validate_producer_census(&origin_registry, meter)?;
    fail_after(injected, Ea4aFailureStage::ProducerCensusValidation)?;
    meter.charge(
        Ea4aResource::DeclarationsVisited,
        ea3e.bound_declarations.records.len(),
    )?;
    fail_after(injected, Ea4aFailureStage::DeclarationInventory)?;
    meter.charge(Ea4aResource::UsesVisited, ea3e.bound_uses.records.len())?;
    fail_after(injected, Ea4aFailureStage::UseInventory)?;
    let disposition_inventory = reconstruct_disposition_inventory(ea3e, meter)?;
    fail_after(injected, Ea4aFailureStage::DeclarationUseRelation)?;
    let claim_classifications = reconstruct_claim_classifications(ea3e, meter)?;
    fail_after(injected, Ea4aFailureStage::ClaimClassification)?;
    let staged_policy_outcomes = reconstruct_policy_outcomes(
        ea3e,
        &origin_registry,
        &disposition_inventory,
        &claim_classifications,
        meter,
        injected,
    )?;
    Ok(Ea4aCoreAuthority {
        origin_registry,
        disposition_inventory,
        claim_classifications,
        staged_policy_outcomes,
    })
}

fn reconstruct_origin_registry(
    meter: &mut Ea4aMeter,
) -> Result<Ea4OriginPolicyRegistry, Ea4aError> {
    reconstruct_origin_registry_in_order(&OriginClass::ALL, meter)
}

fn reconstruct_origin_registry_in_order(
    origins: &[OriginClass],
    meter: &mut Ea4aMeter,
) -> Result<Ea4OriginPolicyRegistry, Ea4aError> {
    meter.charge(Ea4aResource::OriginPolicyRecords, origins.len())?;
    let mut records = Vec::with_capacity(origins.len());
    for origin in origins.iter().copied() {
        let (producer, verifier) = policy_for_origin(origin);
        let mut bytes = Vec::new();
        put_a_bytes(&mut bytes, ORIGIN_REGISTRY_DOMAIN)?;
        bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
        bytes.push(origin.tag());
        bytes.push(producer_tag(producer));
        bytes.push(verifier_tag(verifier));
        bytes.push(0x01);
        records.push(OriginPolicyRecord {
            origin,
            producer,
            verifier,
            completed_profile:
                CompletedProfileApplicabilityClass::ExactAcyclicOrComponentInsensitiveV1,
            canonical_bytes: bytes.into_boxed_slice(),
        });
    }
    records.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if records.len() != OriginClass::ALL.len()
        || records
            .iter()
            .map(|record| record.origin)
            .collect::<BTreeSet<_>>()
            .len()
            != OriginClass::ALL.len()
        || records
            .windows(2)
            .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
    {
        return Err(Ea4aError::OriginRegistryMismatch);
    }
    let mut canonical = Vec::new();
    put_a_bytes(&mut canonical, ORIGIN_REGISTRY_DOMAIN)?;
    canonical.extend_from_slice(&EA4A_VERSION.to_le_bytes());
    put_a_len(&mut canonical, records.len())?;
    for record in &records {
        put_a_bytes(&mut canonical, &record.canonical_bytes)?;
    }
    meter.charge(Ea4aResource::OriginRegistryCanonicalBytes, canonical.len())?;
    let canonical_bytes = canonical.into_boxed_slice();
    Ok(Ea4OriginPolicyRegistry {
        fingerprint: stable_fingerprint(ORIGIN_REGISTRY_DOMAIN, &canonical_bytes),
        canonical_bytes,
        records: records.into_boxed_slice(),
    })
}

fn policy_for_origin(origin: OriginClass) -> (ProducerReachability, OriginVerifierAvailability) {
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

fn validate_producer_census(
    registry: &Ea4OriginPolicyRegistry,
    meter: &mut Ea4aMeter,
) -> Result<(), Ea4aError> {
    meter.charge(Ea4aResource::ProducerCensusRecords, registry.records.len())?;
    let mut expected_meter = Ea4aMeter::new(Ea4aBudgets::default());
    let expected = reconstruct_origin_registry(&mut expected_meter)?;
    ensure_registry_digest_bytes_agree(registry, &expected)?;
    if registry != &expected {
        return Err(Ea4aError::OriginRegistryMismatch);
    }
    let reachable = registry
        .records
        .iter()
        .filter(|record| record.producer == ProducerReachability::ReachableNamedProductionInsertion)
        .collect::<Vec<_>>();
    if reachable.len() != 1
        || reachable[0].origin != OriginClass::DeclaredProtocolContract
        || stable_fingerprint(ORIGIN_REGISTRY_DOMAIN, &registry.canonical_bytes)
            != registry.fingerprint
    {
        return Err(Ea4aError::ProducerCensusMismatch);
    }
    Ok(())
}

fn ensure_registry_digest_bytes_agree(
    left: &Ea4OriginPolicyRegistry,
    right: &Ea4OriginPolicyRegistry,
) -> Result<(), Ea4aError> {
    if left.fingerprint == right.fingerprint && left.canonical_bytes != right.canonical_bytes {
        return Err(Ea4aError::CanonicalDigestCollision);
    }
    Ok(())
}

fn reconstruct_disposition_inventory(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4aMeter,
) -> Result<Ea4DispositionInventory, Ea4aError> {
    let declarations = &ea3e.bound_declarations.records;
    let uses = &ea3e.bound_uses.records;
    if declarations
        .windows(2)
        .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
        || uses
            .windows(2)
            .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
    {
        return Err(Ea4aError::DispositionInventoryMismatch);
    }
    let mut decision_by_use = BTreeMap::new();
    for decision in ea3e.bound_use_decisions.records.iter() {
        let (use_id, kind) = match decision {
            EndpointAwareBoundUseDecision::ApplicableCompleteMatched { use_id } => {
                (*use_id, FinalDispositionKind::ApplicableCompleteMatched)
            }
            EndpointAwareBoundUseDecision::ApplicableEquationDependent { use_id } => (
                *use_id,
                FinalDispositionKind::ApplicableKnownCandidateConformance,
            ),
            EndpointAwareBoundUseDecision::ApplicableOpenProtocol { use_id } => (
                *use_id,
                FinalDispositionKind::ApplicableOpenProtocolProvenance,
            ),
            EndpointAwareBoundUseDecision::ProvenInapplicable { use_id } => {
                (*use_id, FinalDispositionKind::ProvenInapplicable)
            }
        };
        if decision_by_use.insert(use_id, kind).is_some() {
            return Err(Ea4aError::DispositionInventoryMismatch);
        }
    }
    if decision_by_use.len() != uses.len() {
        return Err(Ea4aError::DispositionInventoryMismatch);
    }
    let mut relation = Vec::with_capacity(uses.len());
    let mut dispositions = Vec::with_capacity(uses.len());
    for use_record in uses {
        meter.charge(Ea4aResource::DeclarationUseRelationWork, 1)?;
        let declaration = declarations
            .get(use_record.declaration.0 as usize)
            .filter(|record| record.id == use_record.declaration)
            .ok_or(Ea4aError::DispositionInventoryMismatch)?;
        let kind = decision_by_use
            .get(&use_record.id)
            .copied()
            .ok_or(Ea4aError::DispositionInventoryMismatch)?;
        relation.push((use_record.id, use_record.declaration));
        let mut bytes = Vec::new();
        put_a_bytes(&mut bytes, DISPOSITION_DOMAIN)?;
        bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
        put_a_bytes(&mut bytes, &use_record.canonical_bytes)?;
        put_a_bytes(&mut bytes, &declaration.canonical_bytes)?;
        bytes.push(kind.tag());
        dispositions.push(Ea4UseDisposition {
            use_id: use_record.id,
            declaration: use_record.declaration,
            kind,
            canonical_use_bytes: use_record.canonical_bytes.clone(),
            canonical_bytes: bytes.into_boxed_slice(),
        });
    }
    let declaration_ids = declarations
        .iter()
        .map(|record| record.id)
        .collect::<Vec<_>>();
    let (declaration_preimages, unused) =
        reconstruct_declaration_preimages(&declaration_ids, &relation, meter)?;
    meter.charge(Ea4aResource::UnusedDeclarationRecords, unused.len())?;
    if unused.as_slice() != ea3e.unused_declarations.as_ref() {
        return Err(Ea4aError::DispositionInventoryMismatch);
    }
    let maximal_unknown = reconstruct_maximal_unknown(ea3e, meter)?;
    Ok(Ea4DispositionInventory {
        use_to_declaration: relation.into_boxed_slice(),
        declaration_preimages: declaration_preimages.into_boxed_slice(),
        dispositions: dispositions.into_boxed_slice(),
        maximal_unknown,
        unused_declarations: unused.into_boxed_slice(),
    })
}

fn reconstruct_declaration_preimages(
    declarations: &[ExplicitBoundDeclarationId],
    relation: &[(ExplicitBoundUseId, ExplicitBoundDeclarationId)],
    meter: &mut Ea4aMeter,
) -> Result<(Vec<DeclarationUsePreimage>, Vec<ExplicitBoundDeclarationId>), Ea4aError> {
    let mut preimages = vec![Vec::new(); declarations.len()];
    let mut seen_uses = BTreeSet::new();
    for (use_id, declaration) in relation.iter().copied() {
        meter.charge(Ea4aResource::DeclarationUseRelationWork, 1)?;
        if !seen_uses.insert(use_id) {
            return Err(Ea4aError::DispositionInventoryMismatch);
        }
        let index = declaration.0 as usize;
        if declarations.get(index).copied() != Some(declaration) {
            return Err(Ea4aError::DispositionInventoryMismatch);
        }
        preimages[index].push(use_id);
    }
    let mut records = Vec::with_capacity(declarations.len());
    let mut unused = Vec::new();
    for (index, declaration) in declarations.iter().copied().enumerate() {
        meter.charge(Ea4aResource::DeclarationUseRelationWork, 1)?;
        if declaration.0 as usize != index {
            return Err(Ea4aError::DispositionInventoryMismatch);
        }
        let mut uses = std::mem::take(&mut preimages[index]);
        uses.sort();
        if uses.is_empty() {
            unused.push(declaration);
        }
        records.push(DeclarationUsePreimage {
            declaration,
            uses: uses.into_boxed_slice(),
        });
    }
    Ok((records, unused))
}

fn reconstruct_maximal_unknown(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4aMeter,
) -> Result<Box<[MaximalUnknownObservation]>, Ea4aError> {
    let propagation = &ea3e.propagation;
    let topology = retained_materialized(&propagation.base.source).callable_topology();
    let execution_authority = classify_invocation_execution_authority(propagation)
        .map_err(|_| Ea4aError::DispositionInventoryMismatch)?;
    let mut records = Vec::new();
    for (relation, authority) in propagation
        .topology
        .invocations
        .iter()
        .zip(execution_authority.iter().copied())
    {
        if relation.target != InvocationTargetRelation::MaximalUnknown {
            continue;
        }
        if matches!(
            authority,
            InvocationExecutionAuthority::DetachedCoverageOnly
                | InvocationExecutionAuthority::ControlOwnedTraversal
        ) {
            continue;
        }
        let (expression, _) = expression_anchor(propagation, relation.expression)
            .map_err(|_| Ea4aError::DispositionInventoryMismatch)?;
        let node = snapshot_expression(&propagation.base.source_binding.snapshot, expression)
            .map_err(|_| Ea4aError::DispositionInventoryMismatch)?;
        let local_protocol = match node {
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::UnknownOpenProtocol(protocol),
                ..
            } => *protocol,
            _ => return Err(Ea4aError::DispositionInventoryMismatch),
        };
        let canonical = topology
            .canonical_protocol_identity(local_protocol)
            .cloned()
            .ok_or(Ea4aError::DispositionInventoryMismatch)?;
        let stable = propagation
            .topology
            .coordinates
            .get(relation.invocation.index())
            .map(|coordinate| coordinate.stable.clone())
            .ok_or(Ea4aError::DispositionInventoryMismatch)?;
        records.push(maximal_observation(
            propagation,
            0x01,
            stable,
            local_protocol,
            canonical,
        )?);
    }
    for manifest in propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let CurrentControlManifest::Traversal(traversal) = manifest else {
            continue;
        };
        if traversal.disposition != CurrentTraversalDisposition::MaximalUnknown {
            continue;
        }
        let coordinate = control_equation_coordinate(propagation, traversal.context.equation)
            .map_err(|_| Ea4aError::DispositionInventoryMismatch)?;
        let stable = propagation.topology.coordinates[coordinate.index()]
            .stable
            .clone();
        records.push(maximal_observation(
            propagation,
            0x02,
            stable,
            traversal.context.protocol.local(),
            traversal.context.protocol.canonical().clone(),
        )?);
    }
    records.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if records
        .windows(2)
        .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
    {
        return Err(Ea4aError::DispositionInventoryMismatch);
    }
    meter.charge(Ea4aResource::MaximalUnknownObservations, records.len())?;
    Ok(records.into_boxed_slice())
}

fn validate_disposition_inventory(
    ea3e: &Ea3eReadyOperationalProgram,
    stored: &Ea4DispositionInventory,
    meter: &mut Ea4aMeter,
) -> Result<(), Ea4aError> {
    if reconstruct_disposition_inventory(ea3e, meter)? != *stored {
        return Err(Ea4aError::DispositionInventoryMismatch);
    }
    Ok(())
}

fn maximal_observation(
    propagation: &EndpointPropagationTransaction,
    tag: u8,
    stable_coordinate: StableEndpointCoordinate,
    local_protocol: CallableEntrySignatureId,
    canonical_protocol: crate::pcg::callable_topology::CanonicalCallableProtocolIdentity,
) -> Result<MaximalUnknownObservation, Ea4aError> {
    let mut bytes = Vec::new();
    put_a_bytes(&mut bytes, MAXIMAL_UNKNOWN_DOMAIN)?;
    bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
    bytes.push(tag);
    put_a_bytes(
        &mut bytes,
        propagation.base.source_binding.identity.canonical_bytes(),
    )?;
    put_a_bytes(&mut bytes, stable_coordinate.canonical_bytes())?;
    put_a_bytes(&mut bytes, canonical_protocol.canonical_bytes())?;
    Ok(MaximalUnknownObservation {
        stable_coordinate,
        local_protocol,
        canonical_protocol,
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn reconstruct_claim_classifications(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4aMeter,
) -> Result<Ea4ClaimClassificationTable, Ea4aError> {
    meter.charge(
        Ea4aResource::ClaimClassifications,
        ea3e.bound_declarations.records.len(),
    )?;
    let mut records = Vec::with_capacity(ea3e.bound_declarations.records.len());
    for declaration in ea3e.bound_declarations.records.iter() {
        let shape = classify_claim(&declaration.contract);
        let mut bytes = Vec::new();
        put_a_bytes(&mut bytes, CLAIM_CLASSIFICATION_DOMAIN)?;
        bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
        put_a_bytes(&mut bytes, &declaration.canonical_bytes)?;
        put_a_bytes(&mut bytes, &declaration.contract_bytes)?;
        bytes.push(shape.tag());
        bytes.push(totality_tag(declaration.contract.failure.totality));
        records.push(Ea4ClaimClassification {
            declaration: declaration.id,
            shape,
            totality: declaration.contract.failure.totality,
            contract_bytes: declaration.contract_bytes.clone(),
            canonical_bytes: bytes.into_boxed_slice(),
        });
    }
    if records
        .windows(2)
        .any(|pair| pair[0].declaration >= pair[1].declaration)
    {
        return Err(Ea4aError::ClaimClassificationMismatch);
    }
    Ok(Ea4ClaimClassificationTable {
        records: records.into_boxed_slice(),
    })
}

fn classify_claim(claim: &OperationalSummary) -> V1ClaimShape {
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

fn reconstruct_policy_outcomes(
    ea3e: &Ea3eReadyOperationalProgram,
    registry: &Ea4OriginPolicyRegistry,
    inventory: &Ea4DispositionInventory,
    claims: &Ea4ClaimClassificationTable,
    meter: &mut Ea4aMeter,
    injected: Option<Ea4aFailureStage>,
) -> Result<Ea4PolicyOutcomeTable, Ea4aError> {
    if registry.records.len() != OriginClass::ALL.len()
        || inventory.dispositions.len() != ea3e.bound_uses.records.len()
        || claims.records.len() != ea3e.bound_declarations.records.len()
    {
        return Err(Ea4aError::PolicyOutcomeMismatch);
    }
    let bounds = retained_bounds(&ea3e.propagation.base.source);
    let mut records = Vec::with_capacity(inventory.dispositions.len());
    let mut saw_closed = false;
    let mut saw_open = false;
    let mut saw_inapplicable = false;
    for (use_record, disposition) in ea3e
        .bound_uses
        .records
        .iter()
        .zip(inventory.dispositions.iter())
    {
        if disposition.use_id != use_record.id
            || disposition.declaration != use_record.declaration
            || disposition.canonical_use_bytes != use_record.canonical_bytes
        {
            return Err(Ea4aError::PolicyOutcomeMismatch);
        }
        let declaration = ea3e
            .bound_declarations
            .records
            .get(disposition.declaration.0 as usize)
            .filter(|record| record.id == disposition.declaration)
            .ok_or(Ea4aError::PolicyOutcomeMismatch)?;
        let claim = claims
            .records
            .get(disposition.declaration.0 as usize)
            .filter(|record| record.declaration == disposition.declaration)
            .ok_or(Ea4aError::ClaimClassificationMismatch)?;
        let origin = bounds
            .record(declaration.local_bound)
            .map(|record| record.origin().kind())
            .ok_or(Ea4aError::PolicyOutcomeMismatch)?;
        if !registry
            .records
            .iter()
            .any(|record| record.origin == OriginClass::from_kind(origin))
        {
            return Err(Ea4aError::OriginRegistryMismatch);
        }
        let outcome = match disposition.kind {
            FinalDispositionKind::ProvenInapplicable => {
                let inapplicable = exactly_one_inapplicable(ea3e, use_record.id)?;
                validate_inapplicability(&ea3e.propagation, use_record, inapplicable, meter)?;
                if !saw_inapplicable {
                    saw_inapplicable = true;
                    fail_after(injected, Ea4aFailureStage::FirstInapplicabilityValidation)?;
                }
                Ea4PolicyOutcomeKind::InapplicabilityValidatedForFinalization {
                    proof_bytes: inapplicable.proof_bytes.clone(),
                }
            }
            FinalDispositionKind::ApplicableOpenProtocolProvenance => {
                let pending = exactly_one_pending(ea3e, use_record.id)?;
                if !matches!(
                    pending.core,
                    PendingObligationSemanticCore::OpenProtocolProvenance { .. }
                ) {
                    return Err(Ea4aError::PolicyOutcomeMismatch);
                }
                if !saw_open {
                    saw_open = true;
                    fail_after(injected, Ea4aFailureStage::FirstStagedOpenPolicy)?;
                }
                Ea4PolicyOutcomeKind::AdmissionAuthorityUnavailable {
                    origin,
                    pending_core_bytes: pending.canonical_core_bytes.clone(),
                }
            }
            FinalDispositionKind::ApplicableCompleteMatched => {
                if ea3e
                    .applicable_pending_obligations
                    .records
                    .iter()
                    .any(|pending| pending.use_id == use_record.id)
                {
                    return Err(Ea4aError::PolicyOutcomeMismatch);
                }
                if !saw_closed {
                    saw_closed = true;
                    fail_after(injected, Ea4aFailureStage::FirstStagedClosedPolicy)?;
                }
                Ea4PolicyOutcomeKind::UnsupportedOrigin {
                    origin,
                    completed_profile_check_required: false,
                    pending_core_bytes: None,
                }
            }
            FinalDispositionKind::ApplicableKnownCandidateConformance => {
                let pending = exactly_one_pending(ea3e, use_record.id)?;
                if !matches!(
                    pending.core,
                    PendingObligationSemanticCore::KnownCandidateConformance { .. }
                ) {
                    return Err(Ea4aError::PolicyOutcomeMismatch);
                }
                if !saw_closed {
                    saw_closed = true;
                    fail_after(injected, Ea4aFailureStage::FirstStagedClosedPolicy)?;
                }
                Ea4PolicyOutcomeKind::UnsupportedOrigin {
                    origin,
                    completed_profile_check_required: true,
                    pending_core_bytes: Some(pending.canonical_core_bytes.clone()),
                }
            }
        };
        meter.charge(Ea4aResource::StagedPolicyRecords, 1)?;
        let mut bytes = Vec::new();
        put_a_bytes(&mut bytes, POLICY_OUTCOME_DOMAIN)?;
        bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
        put_a_bytes(&mut bytes, &use_record.canonical_bytes)?;
        put_a_bytes(&mut bytes, &declaration.canonical_bytes)?;
        put_a_bytes(&mut bytes, &claim.canonical_bytes)?;
        encode_policy_outcome(&mut bytes, &outcome)?;
        records.push(Ea4StagedPolicyOutcome {
            use_id: use_record.id,
            declaration: declaration.id,
            claim_shape: claim.shape,
            outcome,
            canonical_use_bytes: use_record.canonical_bytes.clone(),
            canonical_bytes: bytes.into_boxed_slice(),
        });
    }
    validate_staged_policy_order(&records)?;
    Ok(Ea4PolicyOutcomeTable {
        records: records.into_boxed_slice(),
    })
}

fn validate_staged_policy_order(records: &[Ea4StagedPolicyOutcome]) -> Result<(), Ea4aError> {
    if records
        .windows(2)
        .any(|pair| pair[0].canonical_use_bytes >= pair[1].canonical_use_bytes)
    {
        return Err(Ea4aError::PolicyOutcomeMismatch);
    }
    Ok(())
}

fn exactly_one_pending(
    ea3e: &Ea3eReadyOperationalProgram,
    use_id: ExplicitBoundUseId,
) -> Result<&ApplicablePendingObligation, Ea4aError> {
    let mut matching = ea3e
        .applicable_pending_obligations
        .records
        .iter()
        .filter(|record| record.use_id == use_id);
    let result = matching.next().ok_or(Ea4aError::PolicyOutcomeMismatch)?;
    if matching.next().is_some() {
        return Err(Ea4aError::PolicyOutcomeMismatch);
    }
    Ok(result)
}

fn exactly_one_inapplicable(
    ea3e: &Ea3eReadyOperationalProgram,
    use_id: ExplicitBoundUseId,
) -> Result<&ProvenInapplicableExplicitUse, Ea4aError> {
    let mut matching = ea3e
        .inapplicable_uses
        .records
        .iter()
        .filter(|record| record.use_id == use_id);
    let result = matching
        .next()
        .ok_or(Ea4aError::InapplicabilityProofMismatch)?;
    if matching.next().is_some() {
        return Err(Ea4aError::InapplicabilityProofMismatch);
    }
    Ok(result)
}

fn validate_inapplicability(
    propagation: &EndpointPropagationTransaction,
    use_record: &ExplicitBoundUse,
    record: &ProvenInapplicableExplicitUse,
    meter: &mut Ea4aMeter,
) -> Result<(), Ea4aError> {
    meter.charge(Ea4aResource::InapplicabilityProofWork, 1)?;
    let fact = propagation
        .facts
        .records
        .get(use_record.coordinate.index())
        .ok_or(Ea4aError::InapplicabilityProofMismatch)?;
    let PropagatedReachability::ProvenUnreachable(conclusion) = &fact.reachability else {
        return Err(Ea4aError::InapplicabilityProofMismatch);
    };
    let selected = propagation
        .proofs
        .iter()
        .find(|proof| &proof.conclusion == conclusion)
        .ok_or(Ea4aError::InapplicabilityProofMismatch)?;
    let expected = proof_authority_bytes(std::slice::from_ref(selected))
        .map_err(|_| Ea4aError::InapplicabilityProofMismatch)?;
    if record.conclusion != *conclusion
        || record.coordinate != use_record.stable_coordinate
        || record.proof_bytes.as_ref() != expected.as_ref()
    {
        return Err(Ea4aError::InapplicabilityProofMismatch);
    }
    Ok(())
}

fn check_primitive_claim(
    ea1: &SealedEa1LocalOperationalSemanticsAuthority,
    primitive: PrimitiveId,
    supplied_arity: usize,
    claim: &OperationalSummary,
    meter: &mut Ea4aMeter,
    injected: Option<Ea4aFailureStage>,
) -> Result<PrimitiveFactCheck, Ea4aError> {
    meter.charge(Ea4aResource::PrimitiveFactReconstructionWork, 1)?;
    if supplied_arity != primitive.semantic_arity() {
        return Err(Ea4aError::PrimitiveFactAuthorityMismatch);
    }
    ea1.validate_against_executable()
        .map_err(|_| Ea4aError::PrimitiveFactAuthorityMismatch)?;
    let facts = ea1
        .derive_local_facts(&MonoCatNode::CatPrimitive {
            primitive,
            arity: supplied_arity,
        })
        .map_err(|_| Ea4aError::PrimitiveFactAuthorityMismatch)?;
    OperationalBoundProfileV1::ExactOrMaximalUnknown
        .accepts(claim, &facts.intrinsic)
        .map_err(|_| Ea4aError::PrimitiveFactAuthorityMismatch)?;
    fail_after(injected, Ea4aFailureStage::PrimitiveFactReconstruction)?;
    Ok(PrimitiveFactCheck {
        primitive,
        registry_bytes: ea1.primitive_registry_canonical_bytes().into(),
        observed: facts.intrinsic,
    })
}

fn reconstruct_readiness(
    ea3e: &Ea3eReadyOperationalProgram,
    core: &Ea4aCoreAuthority,
    meter: &mut Ea4aMeter,
) -> Result<Ea4aReadinessWitness, Ea4aError> {
    let counts = [
        core.origin_registry.records.len(),
        ea3e.bound_declarations.records.len(),
        ea3e.bound_uses.records.len(),
        core.disposition_inventory.maximal_unknown.len(),
        core.disposition_inventory.unused_declarations.len(),
        core.claim_classifications.records.len(),
        core.staged_policy_outcomes.records.len(),
        meter.aggregate(),
    ];
    let mut bytes = Vec::new();
    put_a_bytes(&mut bytes, READINESS_DOMAIN)?;
    bytes.extend_from_slice(&EA4A_VERSION.to_le_bytes());
    put_a_bytes(&mut bytes, &ea3e.readiness.canonical_bytes)?;
    put_a_bytes(&mut bytes, &core.origin_registry.canonical_bytes)?;
    for count in counts {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| Ea4aError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    Ok(Ea4aReadinessWitness {
        counts,
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn encode_policy_outcome(
    bytes: &mut Vec<u8>,
    outcome: &Ea4PolicyOutcomeKind,
) -> Result<(), Ea4aError> {
    match outcome {
        Ea4PolicyOutcomeKind::InapplicabilityValidatedForFinalization { proof_bytes } => {
            bytes.push(0x01);
            put_a_bytes(bytes, proof_bytes)?;
        }
        Ea4PolicyOutcomeKind::AdmissionAuthorityUnavailable {
            origin,
            pending_core_bytes,
        } => {
            bytes.push(0x02);
            bytes.push(OriginClass::from_kind(*origin).tag());
            put_a_bytes(bytes, pending_core_bytes)?;
        }
        Ea4PolicyOutcomeKind::UnsupportedOrigin {
            origin,
            completed_profile_check_required,
            pending_core_bytes,
        } => {
            bytes.push(0x03);
            bytes.push(OriginClass::from_kind(*origin).tag());
            bytes.push(u8::from(*completed_profile_check_required));
            if let Some(pending) = pending_core_bytes {
                bytes.push(1);
                put_a_bytes(bytes, pending)?;
            } else {
                bytes.push(0);
            }
        }
    }
    Ok(())
}

fn producer_tag(value: ProducerReachability) -> u8 {
    match value {
        ProducerReachability::ReachableNamedProductionInsertion => 0x01,
        ProducerReachability::UnreachableInFrozenProduction => 0x02,
        ProducerReachability::UnreachableAsNewProducer => 0x03,
    }
}

fn verifier_tag(value: OriginVerifierAvailability) -> u8 {
    match value {
        OriginVerifierAvailability::UnsupportedNoDeclarationWitness => 0x01,
        OriginVerifierAvailability::UnsupportedNoCertificatePayloadOrChecker => 0x02,
        OriginVerifierAvailability::UnsupportedNoPrimitiveToProtocolDeclarationBridge => 0x03,
        OriginVerifierAvailability::UnsupportedPreservationIsNotTruth => 0x04,
        OriginVerifierAvailability::UnsupportedNoAdmissionPolicy => 0x05,
    }
}

fn totality_tag(value: Totality) -> u8 {
    match value {
        Totality::ProvenTotal => 0x01,
        Totality::StatusPartial => 0x02,
        Totality::GeneralRecursive => 0x03,
        Totality::Unknown => 0x04,
    }
}

fn put_a_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), Ea4aError> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| Ea4aError::CanonicalEncodingOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn put_a_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), Ea4aError> {
    put_a_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn fail_after(
    injected: Option<Ea4aFailureStage>,
    stage: Ea4aFailureStage,
) -> Result<(), Ea4aError> {
    if injected == Some(stage) {
        Err(Ea4aError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[allow(dead_code)]
mod behavior;

pub(crate) use behavior::{
    EffectAuditFinalization, EffectAuditFinalizationError, EffectAuditedMonoCatProgram,
};

#[cfg(test)]
mod tests;
