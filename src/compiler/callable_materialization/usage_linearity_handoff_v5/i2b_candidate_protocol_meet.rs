//! Private UL-CM-I2B-C candidate-definition and protocol-use meets.
//!
//! This module consumes the sealed I2B-A/B origin and subject-requirement
//! records. It is deliberately not wired into production CallableTopology V4,
//! EffectAudit, UsageLinearity, or any target/backend phase.

use super::i2b_candidate_origin::{
    CandidateOriginArmV1, OrdinaryProtocolUseDeclarationV1, OriginAwareCandidateKnowledgeV1,
    PrivateCandidateOriginReplayV1, PrivateOrdinaryOriginReplayV1,
};
use super::i2b_subject_requirement::{
    CallableRequirementSubjectV1, CandidateSubjectRequirementV1, PreUlRequirementDispositionV1,
    PrivateSubjectRequirementDerivationV1, ProtocolCapabilityGuaranteeV1,
};
use super::*;
use crate::pcg::primitive::PrimitiveId;

const MAX_USE_SITES: usize = 262_144;
const MAX_DECLARATIONS: usize = 262_144;
const MAX_RELATIONS: usize = 262_144;
const MAX_CANDIDATE_MEETS: usize = 1_048_576;
const MAX_MEMBERSHIPS: usize = 4_194_304;
const MAX_MISMATCH_FACTS: usize = 1_048_576;
const MAX_MISMATCH_OBSERVATIONS: usize = 4_194_304;
const MAX_PROTOCOL_MEETS: usize = 262_144;
const MAX_PROSPECTIVE_USES: usize = 262_144;
const MAX_VALIDATION_WORK: usize = 16_777_216;
const MAX_RECONSTRUCTION_WORK: usize = 16_777_216;
const MAX_I2B_C_CANONICAL_BYTES: usize = 67_108_864;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum I2bCandidateMeetError {
    MissingOwner,
    MissingSemanticProtocol,
    LocalSemanticProtocolMismatch,
    MissingOriginBinding,
    ExtraOriginBinding,
    DuplicateOriginBinding,
    MissingSubjectRequirement,
    DuplicateSubjectRequirement,
    ForeignSubjectRequirement,
    ForeignCandidate,
    ForeignSemanticProtocol,
    EmptyClosedCandidateSet,
    DuplicateCandidate,
    InvalidDenseCandidateOrdinals,
    InvalidOrdinaryDeclarationDisposition,
    OpenDeclaredAuthorityUnavailable,
    MalformedClosedAuthority,
    ContributorSatisfactionMismatch,
    CanonicalMeetExactnessMismatch,
    MismatchFactReconstructionMismatch,
    CanonicalRecordMismatch,
    ReconstructionMismatch,
    V4ProjectionMismatch,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    Identity(I1Error),
}

impl From<I1Error> for I2bCandidateMeetError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2bCandidateMeetReadiness {
    pub(super) use_sites: usize,
    pub(super) declarations: usize,
    pub(super) relations: usize,
    pub(super) candidate_meets: usize,
    pub(super) memberships: usize,
    pub(super) mismatch_facts: usize,
    pub(super) mismatch_observations: usize,
    pub(super) protocol_meets: usize,
    pub(super) prospective_uses: usize,
    pub(super) validation_work: usize,
    pub(super) reconstruction_work: usize,
    pub(super) canonical_bytes: usize,
    pub(super) aggregate: usize,
}

#[derive(Clone, Copy, Debug)]
struct I2bCandidateMeetLimits {
    use_sites: usize,
    declarations: usize,
    relations: usize,
    candidate_meets: usize,
    memberships: usize,
    mismatch_facts: usize,
    mismatch_observations: usize,
    protocol_meets: usize,
    prospective_uses: usize,
    validation_work: usize,
    reconstruction_work: usize,
    canonical_bytes: usize,
    aggregate: usize,
}

impl Default for I2bCandidateMeetLimits {
    fn default() -> Self {
        Self {
            use_sites: MAX_USE_SITES,
            declarations: MAX_DECLARATIONS,
            relations: MAX_RELATIONS,
            candidate_meets: MAX_CANDIDATE_MEETS,
            memberships: MAX_MEMBERSHIPS,
            mismatch_facts: MAX_MISMATCH_FACTS,
            mismatch_observations: MAX_MISMATCH_OBSERVATIONS,
            protocol_meets: MAX_PROTOCOL_MEETS,
            prospective_uses: MAX_PROSPECTIVE_USES,
            validation_work: MAX_VALIDATION_WORK,
            reconstruction_work: MAX_RECONSTRUCTION_WORK,
            canonical_bytes: MAX_I2B_C_CANONICAL_BYTES,
            aggregate: MAX_AGGREGATE_WORK,
        }
    }
}

struct I2bCandidateMeetBudget {
    limits: I2bCandidateMeetLimits,
    counters: I2bCandidateMeetReadiness,
}

impl I2bCandidateMeetBudget {
    fn new(limits: I2bCandidateMeetLimits) -> Self {
        Self {
            limits,
            counters: I2bCandidateMeetReadiness::default(),
        }
    }

    fn charge(
        value: &mut usize,
        amount: usize,
        resource: &'static str,
        limit: usize,
    ) -> Result<(), I2bCandidateMeetError> {
        *value = value
            .checked_add(amount)
            .ok_or(I2bCandidateMeetError::ResourceCounterOverflow(resource))?;
        if *value > limit {
            return Err(I2bCandidateMeetError::ResourceLimitExceeded { resource, limit });
        }
        Ok(())
    }

    fn aggregate(&mut self, amount: usize) -> Result<(), I2bCandidateMeetError> {
        Self::charge(
            &mut self.counters.aggregate,
            amount,
            "aggregate I2B-C work",
            self.limits.aggregate,
        )
    }

    fn count(
        &mut self,
        resource: &'static str,
        amount: usize,
    ) -> Result<(), I2bCandidateMeetError> {
        let (value, limit) = match resource {
            "use sites" => (&mut self.counters.use_sites, self.limits.use_sites),
            "declarations" => (&mut self.counters.declarations, self.limits.declarations),
            "relations" => (&mut self.counters.relations, self.limits.relations),
            "candidate meets" => (
                &mut self.counters.candidate_meets,
                self.limits.candidate_meets,
            ),
            "memberships" => (&mut self.counters.memberships, self.limits.memberships),
            "mismatch facts" => (
                &mut self.counters.mismatch_facts,
                self.limits.mismatch_facts,
            ),
            "mismatch observations" => (
                &mut self.counters.mismatch_observations,
                self.limits.mismatch_observations,
            ),
            "protocol meets" => (
                &mut self.counters.protocol_meets,
                self.limits.protocol_meets,
            ),
            "prospective uses" => (
                &mut self.counters.prospective_uses,
                self.limits.prospective_uses,
            ),
            "validation work" => (
                &mut self.counters.validation_work,
                self.limits.validation_work,
            ),
            "reconstruction work" => (
                &mut self.counters.reconstruction_work,
                self.limits.reconstruction_work,
            ),
            _ => {
                return Err(I2bCandidateMeetError::ResourceCounterOverflow(
                    "unknown I2B-C resource",
                ));
            }
        };
        Self::charge(value, amount, resource, limit)?;
        self.aggregate(amount)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bCandidateMeetError> {
        Self::charge(
            &mut self.counters.canonical_bytes,
            amount,
            "I2B-C canonical bytes",
            self.limits.canonical_bytes,
        )?;
        self.aggregate(amount)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtocolUseKindV1 {
    OrdinaryIndirectCall,
    OptionTraversalCallback,
    VectorTraversalCallback,
}

impl ProtocolUseKindV1 {
    fn tag(self) -> u8 {
        match self {
            Self::OrdinaryIndirectCall => 1,
            Self::OptionTraversalCallback => 2,
            Self::VectorTraversalCallback => 3,
        }
    }

    fn traversal(primitive: PrimitiveId) -> Result<Self, I2bCandidateMeetError> {
        match primitive {
            PrimitiveId::OptionMap => Ok(Self::OptionTraversalCallback),
            PrimitiveId::VectorMap => Ok(Self::VectorTraversalCallback),
            _ => Err(I2bCandidateMeetError::MalformedClosedAuthority),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableProtocolUseSiteV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: Box<[u16]>,
    kind: ProtocolUseKindV1,
    callback_component_path: Box<[u16]>,
    identity: StableCallableProtocolUseSiteIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GeneratedUseDeclarationV1 {
    producer: StableCallableProtocolDeclarationProducerIdentityV1,
    declaration: StableCallableProtocolDeclarationIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PrivateCallableProtocolUseRelationV1 {
    Closed {
        local_lookup_coordinate: CallableEntrySignatureId,
        use_site: StableCallableProtocolUseSiteIdentityV1,
        declaration: StableCallableProtocolDeclarationIdentity,
        semantic_protocol: CallableSemanticProtocolIdentity,
        identity: StableCallableProtocolUseRelationIdentityV1,
    },
    OpenUnresolved {
        local_lookup_coordinate: CallableEntrySignatureId,
        use_site: StableCallableProtocolUseSiteIdentityV1,
        semantic_protocol: CallableSemanticProtocolIdentity,
        identity: StableCallableProtocolUseRelationIdentityV1,
    },
}

impl PrivateCallableProtocolUseRelationV1 {
    fn identity(&self) -> &StableCallableProtocolUseRelationIdentityV1 {
        match self {
            Self::Closed { identity, .. } | Self::OpenUnresolved { identity, .. } => identity,
        }
    }

    fn semantic(&self) -> &CallableSemanticProtocolIdentity {
        match self {
            Self::Closed {
                semantic_protocol, ..
            }
            | Self::OpenUnresolved {
                semantic_protocol, ..
            } => semantic_protocol,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClosedCandidateMeetStageV1 {
    CandidateDefinitionSubjectMeet,
    ProtocolCandidateMeet,
}

impl ClosedCandidateMeetStageV1 {
    fn tag(self) -> u8 {
        match self {
            Self::CandidateDefinitionSubjectMeet => 1,
            Self::ProtocolCandidateMeet => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateDefinitionSubjectV1 {
    candidate_owner: StableCallableOwnerDefinitionIdentityV5,
    flow_occurrence: StableCallableFlowOccurrenceIdentityV1,
    candidate_arm: StableCallableCandidateOriginSetIdentityV1,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    identity: StableCandidateDefinitionSubjectIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MeetFieldsV1 {
    invocation: InvocationMultiplicity,
    environment: EnvironmentConsumption,
    capability: ProtocolCapabilityGuaranteeV1,
    capture_lifetime: CaptureLifetimeClass,
    escape: CallableEscapePolicy,
    parameter_profile: SemanticParameterUsageProfileV1,
    result_mode: SemanticResultUsageMode,
    result_identity: StableSemanticResultUsageModeIdentityV1,
    disposition: PreUlRequirementDispositionV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MeetMismatchStageV1 {
    CandidateDefinitionMeet,
    ProtocolCandidateMeet,
}

impl MeetMismatchStageV1 {
    fn tag(self) -> u8 {
        match self {
            Self::CandidateDefinitionMeet => 1,
            Self::ProtocolCandidateMeet => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MeetMismatchFieldV1 {
    EnvironmentConsumption,
    CaptureLifetime,
    LogicalParameterProfile,
    ResultMode,
}

impl MeetMismatchFieldV1 {
    fn tag(self) -> u8 {
        match self {
            Self::EnvironmentConsumption => 1,
            Self::CaptureLifetime => 2,
            Self::LogicalParameterProfile => 3,
            Self::ResultMode => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MeetMismatchObservationV1 {
    participant: Box<[u8]>,
    observed_value: Box<[u8]>,
    lifted_candidate: Option<(u32, StableCallableCandidateOriginSetIdentityV1, Box<[u8]>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalMeetMismatchFactV1 {
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    observations: Box<[MeetMismatchObservationV1]>,
    identity: StableMeetMismatchFactIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateCallableUsageRequirementV1 {
    subject: CandidateDefinitionSubjectV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    fields: MeetFieldsV1,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    candidate_origin_declarations: Box<[StableCallableProtocolDeclarationIdentity]>,
    canonical_bytes: Box<[u8]>,
    identity: StableCandidateDefinitionRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalCandidateNoCommonProtocolV1 {
    subject: CandidateDefinitionSubjectV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    candidate_origin_declarations: Box<[StableCallableProtocolDeclarationIdentity]>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableCandidateNoCommonProtocolIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CandidateDefinitionMeetOutcomeV1 {
    Requirement(CandidateCallableUsageRequirementV1),
    NoCommonProtocol(CanonicalCandidateNoCommonProtocolV1),
}

impl CandidateDefinitionMeetOutcomeV1 {
    fn canonical_bytes(&self) -> &[u8] {
        match self {
            Self::Requirement(value) => &value.canonical_bytes,
            Self::NoCommonProtocol(value) => &value.canonical_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateArmOutcomeV1 {
    ordinal: u32,
    arm: StableCallableCandidateOriginSetIdentityV1,
    candidate: StableCallableOwnerDefinitionIdentityV5,
    outcome: CandidateDefinitionMeetOutcomeV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableProtocolUsageRequirementV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    fields: MeetFieldsV1,
    candidate_requirements: Box<[StableCandidateDefinitionRequirementIdentityV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableProtocolUsageRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalClosedUseNoCommonProtocolV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    candidate_outcomes: Box<[CandidateArmOutcomeV1]>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableClosedUseNoCommonProtocolIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ClosedProtocolUseMeetOutcomeV1 {
    Requirement(CallableProtocolUsageRequirementV1),
    NoCommonProtocol(CanonicalClosedUseNoCommonProtocolV1),
}

impl ClosedProtocolUseMeetOutcomeV1 {
    fn canonical_bytes(&self) -> &[u8] {
        match self {
            Self::Requirement(value) => &value.canonical_bytes,
            Self::NoCommonProtocol(value) => &value.canonical_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenProtocolUseOutcomeV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    relation: StableCallableProtocolUseRelationIdentityV1,
    semantic_protocol: CallableSemanticProtocolIdentity,
    identity: StableOpenProtocolUseOutcomeIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ProspectiveUseOutcomeV1 {
    Closed {
        declaration: GeneratedUseDeclarationV1,
        relation: PrivateCallableProtocolUseRelationV1,
        candidates: Box<[CandidateArmOutcomeV1]>,
        outcome: ClosedProtocolUseMeetOutcomeV1,
    },
    Open {
        relation: PrivateCallableProtocolUseRelationV1,
        outcome: OpenProtocolUseOutcomeV1,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProspectiveOrdinaryProtocolUseV1 {
    site: CallableProtocolUseSiteV1,
    outcome: ProspectiveUseOutcomeV1,
    identity: StableProspectiveOrdinaryProtocolUseIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProspectiveTraversalProtocolUseV1 {
    site: CallableProtocolUseSiteV1,
    primitive: PrimitiveId,
    outcome: ProspectiveUseOutcomeV1,
    identity: StableProspectiveTraversalProtocolUseIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateCandidateProtocolMeetDerivationV1 {
    ordinary: Box<[ProspectiveOrdinaryProtocolUseV1]>,
    traversal: Box<[ProspectiveTraversalProtocolUseV1]>,
    subject_requirement_root: StablePrivateSubjectRequirementDerivationIdentityV1,
    root: StablePrivateCandidateProtocolMeetIdentityV1,
    pub(super) readiness: I2bCandidateMeetReadiness,
}

fn invocation_tag(value: InvocationMultiplicity) -> u8 {
    match value {
        InvocationMultiplicity::AtMostOnce => 1,
        InvocationMultiplicity::Multiple => 2,
    }
}

fn environment_tag(value: EnvironmentConsumption) -> u8 {
    match value {
        EnvironmentConsumption::Borrowed => 1,
        EnvironmentConsumption::Consumed => 2,
    }
}

fn lifetime_tag(value: CaptureLifetimeClass) -> u8 {
    match value {
        CaptureLifetimeClass::NoCaptures => 1,
        CaptureLifetimeClass::CapturedEnvironment => 2,
        CaptureLifetimeClass::Static => 3,
    }
}

fn escape_tag(value: CallableEscapePolicy) -> u8 {
    match value {
        CallableEscapePolicy::CallBound => 1,
        CallableEscapePolicy::MayEscape => 2,
    }
}

fn disposition_tag(value: PreUlRequirementDispositionV1) -> u8 {
    match value {
        PreUlRequirementDispositionV1::PreUlWellFormed => 1,
        PreUlRequirementDispositionV1::PostUlConformanceRequired => 2,
        PreUlRequirementDispositionV1::UnsupportedInV1 => 3,
    }
}

fn result_mode_bytes(value: &SemanticResultUsageMode) -> Box<[u8]> {
    let mut bytes = Vec::new();
    value.encode(&mut bytes);
    bytes.into_boxed_slice()
}

fn use_site(
    owner_definition: DefId,
    structural_occurrence: &[u16],
    kind: ProtocolUseKindV1,
    callback_component_path: &[u16],
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CallableProtocolUseSiteV1, I2bCandidateMeetError> {
    budget.count("use sites", 1)?;
    let owner = shadow
        .owners
        .get(&owner_definition)
        .ok_or(I2bCandidateMeetError::MissingOwner)?
        .clone();
    let mut payload = vec![kind.tag()];
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_path(&mut payload, structural_occurrence)?;
    write_path(&mut payload, callback_component_path)?;
    payload.push(1); // schema V1
    budget
        .canonical_bytes(StableCallableProtocolUseSiteIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableCallableProtocolUseSiteIdentityV1::mint(session, payload)?;
    Ok(CallableProtocolUseSiteV1 {
        owner,
        structural_occurrence: structural_occurrence.to_vec().into_boxed_slice(),
        kind,
        callback_component_path: callback_component_path.to_vec().into_boxed_slice(),
        identity,
    })
}

fn generated_declaration(
    site: &CallableProtocolUseSiteV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<GeneratedUseDeclarationV1, I2bCandidateMeetError> {
    budget.count("declarations", 1)?;
    let mut producer_payload = vec![5];
    write_bytes(&mut producer_payload, site.identity.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableProtocolDeclarationProducerIdentityV1::DOMAIN.len() + producer_payload.len(),
    )?;
    let producer =
        StableCallableProtocolDeclarationProducerIdentityV1::mint(session, producer_payload)?;
    let mut declaration_payload = vec![5];
    write_bytes(&mut declaration_payload, producer.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableProtocolDeclarationIdentity::DOMAIN.len() + declaration_payload.len(),
    )?;
    let declaration =
        StableCallableProtocolDeclarationIdentity::mint(session, declaration_payload)?;
    Ok(GeneratedUseDeclarationV1 {
        producer,
        declaration,
    })
}

fn validate_local_semantic(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
) -> Result<(), I2bCandidateMeetError> {
    let resolved = shadow
        .semantic
        .protocols
        .get(&local)
        .ok_or(I2bCandidateMeetError::MissingSemanticProtocol)?;
    if resolved.canonical_bytes() != semantic.canonical_bytes() {
        return Err(I2bCandidateMeetError::LocalSemanticProtocolMismatch);
    }
    Ok(())
}

fn closed_relation(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    validate_local_semantic(shadow, local, semantic)?;
    budget.count("relations", 1)?;
    let mut payload = vec![1];
    write_bytes(&mut payload, site.identity.canonical_bytes())?;
    write_bytes(&mut payload, declaration.declaration.canonical_bytes())?;
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableProtocolUseRelationIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableProtocolUseRelationIdentityV1::mint(session, payload)?;
    Ok(PrivateCallableProtocolUseRelationV1::Closed {
        local_lookup_coordinate: local,
        use_site: site.identity.clone(),
        declaration: declaration.declaration.clone(),
        semantic_protocol: semantic.clone(),
        identity,
    })
}

fn open_relation(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    validate_local_semantic(shadow, local, semantic)?;
    budget.count("relations", 1)?;
    let mut payload = vec![2, 1]; // OpenUnresolved + OpenAdmissionRequired
    write_bytes(&mut payload, site.identity.canonical_bytes())?;
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableProtocolUseRelationIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableProtocolUseRelationIdentityV1::mint(session, payload)?;
    Ok(PrivateCallableProtocolUseRelationV1::OpenUnresolved {
        local_lookup_coordinate: local,
        use_site: site.identity.clone(),
        semantic_protocol: semantic.clone(),
        identity,
    })
}

fn encoded_invocation(kind: u8, identity: &[u8]) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    let mut bytes = vec![kind];
    write_bytes(&mut bytes, identity)?;
    Ok(bytes.into_boxed_slice())
}

fn contributors_for_arm<'a>(
    invocation: &[u8],
    arm: &CandidateOriginArmV1,
    subjects: &'a PrivateSubjectRequirementDerivationV1,
) -> Result<Vec<&'a CandidateSubjectRequirementV1>, I2bCandidateMeetError> {
    let bindings = subjects
        .origin_bindings
        .iter()
        .filter(|binding| {
            binding.invocation.as_ref() == invocation
                && binding.candidate_arm.canonical_bytes() == arm.identity.canonical_bytes()
        })
        .collect::<Vec<_>>();
    if bindings.len() != arm.origins.len() {
        return Err(I2bCandidateMeetError::MissingOriginBinding);
    }
    let origin_ids = arm
        .origins
        .iter()
        .map(|origin| origin.identity().canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    let mut seen_origins = BTreeSet::new();
    let mut contributors = Vec::with_capacity(bindings.len());
    for binding in bindings {
        if !origin_ids.contains(binding.origin.canonical_bytes()) {
            return Err(I2bCandidateMeetError::ExtraOriginBinding);
        }
        if !seen_origins.insert(binding.origin.canonical_bytes().to_vec()) {
            return Err(I2bCandidateMeetError::DuplicateOriginBinding);
        }
        let mut matches = subjects.requirements.iter().filter(|requirement| {
            requirement.identity.canonical_bytes() == binding.requirement.canonical_bytes()
        });
        let requirement = matches
            .next()
            .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
        if matches.next().is_some() {
            return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
        }
        let requirement_owner = match &requirement.subject {
            CallableRequirementSubjectV1::DirectDefinition { definition, .. } => definition,
            CallableRequirementSubjectV1::Construction {
                produced_definition,
                ..
            }
            | CallableRequirementSubjectV1::CurrentClosureReference {
                produced_definition,
                ..
            } => produced_definition,
        };
        if requirement_owner.canonical_bytes() != arm.candidate.canonical_bytes() {
            return Err(I2bCandidateMeetError::ForeignCandidate);
        }
        contributors.push(requirement);
    }
    if seen_origins.len() != origin_ids.len() {
        return Err(I2bCandidateMeetError::MissingOriginBinding);
    }
    contributors.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if contributors
        .windows(2)
        .any(|pair| pair[0].canonical_bytes == pair[1].canonical_bytes)
    {
        return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
    }
    Ok(contributors)
}

fn candidate_subject(
    arm: &CandidateOriginArmV1,
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CandidateDefinitionSubjectV1, I2bCandidateMeetError> {
    if contributors.is_empty() {
        return Err(I2bCandidateMeetError::MissingSubjectRequirement);
    }
    let mut payload = Vec::new();
    write_bytes(&mut payload, arm.candidate.canonical_bytes())?;
    write_bytes(&mut payload, arm.occurrence.canonical_bytes())?;
    write_bytes(&mut payload, arm.identity.canonical_bytes())?;
    write_len(&mut payload, contributors.len())?;
    for contributor in contributors {
        write_bytes(&mut payload, contributor.identity.canonical_bytes())?;
    }
    budget.canonical_bytes(
        StableCandidateDefinitionSubjectIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCandidateDefinitionSubjectIdentityV1::mint(session, payload)?;
    Ok(CandidateDefinitionSubjectV1 {
        candidate_owner: arm.candidate.clone(),
        flow_occurrence: arm.occurrence.clone(),
        candidate_arm: arm.identity.clone(),
        contributors: contributors
            .iter()
            .map(|requirement| requirement.identity.clone())
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        identity,
    })
}

fn requirement_producer(
    stage: ClosedCandidateMeetStageV1,
    contributors: impl IntoIterator<Item = Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<StableCallableRequirementProducerIdentity, I2bCandidateMeetError> {
    let contributors = contributors.into_iter().collect::<Vec<_>>();
    let mut payload = vec![0xc1, stage.tag()];
    write_len(&mut payload, contributors.len())?;
    for contributor in &contributors {
        write_bytes(&mut payload, contributor)?;
    }
    budget
        .canonical_bytes(StableCallableRequirementProducerIdentity::DOMAIN.len() + payload.len())?;
    Ok(StableCallableRequirementProducerIdentity::mint(
        session, payload,
    )?)
}

fn disposition_max(
    left: PreUlRequirementDispositionV1,
    right: PreUlRequirementDispositionV1,
) -> PreUlRequirementDispositionV1 {
    if disposition_tag(left) >= disposition_tag(right) {
        left
    } else {
        right
    }
}

fn combine_subject_fields(
    contributors: &[&CandidateSubjectRequirementV1],
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    let first = contributors[0];
    let mut mismatch = Vec::new();
    if contributors
        .iter()
        .any(|value| value.environment != first.environment)
    {
        mismatch.push(MeetMismatchFieldV1::EnvironmentConsumption);
    }
    if contributors
        .iter()
        .any(|value| value.capture_lifetime != first.capture_lifetime)
    {
        mismatch.push(MeetMismatchFieldV1::CaptureLifetime);
    }
    if contributors
        .iter()
        .any(|value| value.parameter_profile != first.parameter_profile)
    {
        mismatch.push(MeetMismatchFieldV1::LogicalParameterProfile);
    }
    if contributors
        .iter()
        .any(|value| value.result_mode != first.result_mode)
    {
        mismatch.push(MeetMismatchFieldV1::ResultMode);
    }
    if !mismatch.is_empty() {
        return Err(mismatch);
    }
    Ok(MeetFieldsV1 {
        invocation: if contributors
            .iter()
            .any(|value| value.invocation == InvocationMultiplicity::AtMostOnce)
        {
            InvocationMultiplicity::AtMostOnce
        } else {
            InvocationMultiplicity::Multiple
        },
        environment: first.environment,
        capability: ProtocolCapabilityGuaranteeV1 {
            guarantees_duplicable: contributors
                .iter()
                .all(|value| value.capability.guarantees_duplicable),
            guarantees_discardable: contributors
                .iter()
                .all(|value| value.capability.guarantees_discardable),
        },
        capture_lifetime: first.capture_lifetime,
        escape: if contributors
            .iter()
            .any(|value| value.escape == CallableEscapePolicy::CallBound)
        {
            CallableEscapePolicy::CallBound
        } else {
            CallableEscapePolicy::MayEscape
        },
        parameter_profile: first.parameter_profile.clone(),
        result_mode: first.result_mode.clone(),
        result_identity: first.result_identity.clone(),
        disposition: contributors.iter().fold(
            PreUlRequirementDispositionV1::PreUlWellFormed,
            |value, contributor| disposition_max(value, contributor.disposition),
        ),
    })
}

fn combine_candidate_fields(
    contributors: &[&CandidateCallableUsageRequirementV1],
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    let first = &contributors[0].fields;
    let mut mismatch = Vec::new();
    if contributors
        .iter()
        .any(|value| value.fields.environment != first.environment)
    {
        mismatch.push(MeetMismatchFieldV1::EnvironmentConsumption);
    }
    if contributors
        .iter()
        .any(|value| value.fields.capture_lifetime != first.capture_lifetime)
    {
        mismatch.push(MeetMismatchFieldV1::CaptureLifetime);
    }
    if contributors
        .iter()
        .any(|value| value.fields.parameter_profile != first.parameter_profile)
    {
        mismatch.push(MeetMismatchFieldV1::LogicalParameterProfile);
    }
    if contributors
        .iter()
        .any(|value| value.fields.result_mode != first.result_mode)
    {
        mismatch.push(MeetMismatchFieldV1::ResultMode);
    }
    if !mismatch.is_empty() {
        return Err(mismatch);
    }
    Ok(MeetFieldsV1 {
        invocation: if contributors
            .iter()
            .any(|value| value.fields.invocation == InvocationMultiplicity::AtMostOnce)
        {
            InvocationMultiplicity::AtMostOnce
        } else {
            InvocationMultiplicity::Multiple
        },
        environment: first.environment,
        capability: ProtocolCapabilityGuaranteeV1 {
            guarantees_duplicable: contributors
                .iter()
                .all(|value| value.fields.capability.guarantees_duplicable),
            guarantees_discardable: contributors
                .iter()
                .all(|value| value.fields.capability.guarantees_discardable),
        },
        capture_lifetime: first.capture_lifetime,
        escape: if contributors
            .iter()
            .any(|value| value.fields.escape == CallableEscapePolicy::CallBound)
        {
            CallableEscapePolicy::CallBound
        } else {
            CallableEscapePolicy::MayEscape
        },
        parameter_profile: first.parameter_profile.clone(),
        result_mode: first.result_mode.clone(),
        result_identity: first.result_identity.clone(),
        disposition: contributors.iter().fold(
            PreUlRequirementDispositionV1::PreUlWellFormed,
            |value, contributor| disposition_max(value, contributor.fields.disposition),
        ),
    })
}

fn encode_fields(bytes: &mut Vec<u8>, fields: &MeetFieldsV1) -> Result<(), I1Error> {
    bytes.push(invocation_tag(fields.invocation));
    bytes.push(environment_tag(fields.environment));
    bytes.push(u8::from(fields.capability.guarantees_duplicable));
    bytes.push(u8::from(fields.capability.guarantees_discardable));
    bytes.push(lifetime_tag(fields.capture_lifetime));
    bytes.push(escape_tag(fields.escape));
    write_bytes(bytes, fields.parameter_profile.identity.canonical_bytes())?;
    write_bytes(bytes, fields.result_identity.canonical_bytes())?;
    bytes.push(disposition_tag(fields.disposition));
    Ok(())
}

fn canonical_candidate_requirement_payload(
    requirement: &CandidateCallableUsageRequirementV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    let mut payload = vec![1];
    write_bytes(&mut payload, requirement.subject.identity.canonical_bytes())?;
    write_bytes(&mut payload, requirement.use_declaration.canonical_bytes())?;
    write_bytes(
        &mut payload,
        requirement.semantic_protocol.canonical_bytes(),
    )?;
    write_bytes(&mut payload, requirement.producer.canonical_bytes())?;
    write_len(&mut payload, requirement.contributors.len())?;
    for contributor in requirement.contributors.iter() {
        write_bytes(&mut payload, contributor.canonical_bytes())?;
    }
    write_len(
        &mut payload,
        requirement.candidate_origin_declarations.len(),
    )?;
    for declaration in requirement.candidate_origin_declarations.iter() {
        write_bytes(&mut payload, declaration.canonical_bytes())?;
    }
    encode_fields(&mut payload, &requirement.fields)?;
    Ok(payload)
}

fn canonical_protocol_requirement_payload(
    requirement: &CallableProtocolUsageRequirementV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    let mut payload = vec![1];
    write_bytes(&mut payload, requirement.use_site.canonical_bytes())?;
    write_bytes(&mut payload, requirement.use_declaration.canonical_bytes())?;
    write_bytes(
        &mut payload,
        requirement.semantic_protocol.canonical_bytes(),
    )?;
    write_bytes(&mut payload, requirement.producer.canonical_bytes())?;
    write_len(&mut payload, requirement.candidate_requirements.len())?;
    for contributor in requirement.candidate_requirements.iter() {
        write_bytes(&mut payload, contributor.canonical_bytes())?;
    }
    encode_fields(&mut payload, &requirement.fields)?;
    Ok(payload)
}

fn canonical_identity_bytes(domain: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(domain.len() + payload.len());
    bytes.extend_from_slice(domain);
    bytes.extend_from_slice(payload);
    bytes
}

fn observed_subject_value(
    requirement: &CandidateSubjectRequirementV1,
    field: MeetMismatchFieldV1,
) -> Box<[u8]> {
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            vec![environment_tag(requirement.environment)].into_boxed_slice()
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            vec![lifetime_tag(requirement.capture_lifetime)].into_boxed_slice()
        }
        MeetMismatchFieldV1::LogicalParameterProfile => requirement
            .parameter_profile
            .identity
            .canonical_bytes()
            .to_vec()
            .into_boxed_slice(),
        MeetMismatchFieldV1::ResultMode => result_mode_bytes(&requirement.result_mode),
    }
}

fn observed_candidate_value(
    requirement: &CandidateCallableUsageRequirementV1,
    field: MeetMismatchFieldV1,
) -> Box<[u8]> {
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            vec![environment_tag(requirement.fields.environment)].into_boxed_slice()
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            vec![lifetime_tag(requirement.fields.capture_lifetime)].into_boxed_slice()
        }
        MeetMismatchFieldV1::LogicalParameterProfile => requirement
            .fields
            .parameter_profile
            .identity
            .canonical_bytes()
            .to_vec()
            .into_boxed_slice(),
        MeetMismatchFieldV1::ResultMode => result_mode_bytes(&requirement.fields.result_mode),
    }
}

fn mint_mismatch_fact(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    mut observations: Vec<MeetMismatchObservationV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CanonicalMeetMismatchFactV1, I2bCandidateMeetError> {
    budget.count("mismatch facts", 1)?;
    budget.count("mismatch observations", observations.len())?;
    observations.sort_by(|left, right| {
        left.participant
            .cmp(&right.participant)
            .then_with(|| left.observed_value.cmp(&right.observed_value))
    });
    if observations
        .windows(2)
        .any(|pair| pair[0].participant == pair[1].participant)
    {
        return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
    }
    let mut payload = vec![stage.tag(), field.tag()];
    write_len(&mut payload, observations.len())?;
    for observation in &observations {
        write_bytes(&mut payload, &observation.participant)?;
        write_bytes(&mut payload, &observation.observed_value)?;
        match &observation.lifted_candidate {
            Some((ordinal, arm, outcome)) => {
                payload.push(1);
                payload.extend_from_slice(&ordinal.to_le_bytes());
                write_bytes(&mut payload, arm.canonical_bytes())?;
                write_bytes(&mut payload, outcome)?;
            }
            None => payload.push(0),
        }
    }
    budget.canonical_bytes(StableMeetMismatchFactIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableMeetMismatchFactIdentityV1::mint(session, payload)?;
    Ok(CanonicalMeetMismatchFactV1 {
        stage,
        field,
        observations: observations.into_boxed_slice(),
        identity,
    })
}

fn candidate_mismatch_facts(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    let mut facts = Vec::new();
    for field in fields {
        facts.push(mint_mismatch_fact(
            MeetMismatchStageV1::CandidateDefinitionMeet,
            *field,
            contributors
                .iter()
                .map(|requirement| MeetMismatchObservationV1 {
                    participant: requirement
                        .identity
                        .canonical_bytes()
                        .to_vec()
                        .into_boxed_slice(),
                    observed_value: observed_subject_value(requirement, *field),
                    lifted_candidate: None,
                })
                .collect(),
            session,
            budget,
        )?);
    }
    facts.sort_by(|left, right| {
        left.field.cmp(&right.field).then_with(|| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        })
    });
    Ok(facts.into_boxed_slice())
}

fn protocol_mismatch_facts(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateCallableUsageRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    let mut facts = Vec::new();
    for field in fields {
        facts.push(mint_mismatch_fact(
            MeetMismatchStageV1::ProtocolCandidateMeet,
            *field,
            contributors
                .iter()
                .map(|requirement| MeetMismatchObservationV1 {
                    participant: requirement
                        .identity
                        .canonical_bytes()
                        .to_vec()
                        .into_boxed_slice(),
                    observed_value: observed_candidate_value(requirement, *field),
                    lifted_candidate: None,
                })
                .collect(),
            session,
            budget,
        )?);
    }
    facts.sort_by(|left, right| {
        left.field.cmp(&right.field).then_with(|| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        })
    });
    Ok(facts.into_boxed_slice())
}

fn validate_subject_satisfaction(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    for value in contributors {
        budget.count("validation work", 1)?;
        let capability_ok = (!stored.capability.guarantees_duplicable
            || value.capability.guarantees_duplicable)
            && (!stored.capability.guarantees_discardable
                || value.capability.guarantees_discardable);
        let invocation_ok = stored.invocation == value.invocation
            || (stored.invocation == InvocationMultiplicity::AtMostOnce
                && value.invocation == InvocationMultiplicity::Multiple);
        let escape_ok = stored.escape == value.escape
            || (stored.escape == CallableEscapePolicy::CallBound
                && value.escape == CallableEscapePolicy::MayEscape);
        if !capability_ok
            || !invocation_ok
            || stored.environment != value.environment
            || stored.capture_lifetime != value.capture_lifetime
            || !escape_ok
            || stored.parameter_profile != value.parameter_profile
            || stored.result_mode != value.result_mode
            || disposition_tag(stored.disposition) < disposition_tag(value.disposition)
        {
            return Err(I2bCandidateMeetError::ContributorSatisfactionMismatch);
        }
    }
    Ok(())
}

fn validate_candidate_satisfaction(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    for value in contributors {
        budget.count("validation work", 1)?;
        let fields = &value.fields;
        let capability_ok = (!stored.capability.guarantees_duplicable
            || fields.capability.guarantees_duplicable)
            && (!stored.capability.guarantees_discardable
                || fields.capability.guarantees_discardable);
        let invocation_ok = stored.invocation == fields.invocation
            || (stored.invocation == InvocationMultiplicity::AtMostOnce
                && fields.invocation == InvocationMultiplicity::Multiple);
        let escape_ok = stored.escape == fields.escape
            || (stored.escape == CallableEscapePolicy::CallBound
                && fields.escape == CallableEscapePolicy::MayEscape);
        if !capability_ok
            || !invocation_ok
            || stored.environment != fields.environment
            || stored.capture_lifetime != fields.capture_lifetime
            || !escape_ok
            || stored.parameter_profile != fields.parameter_profile
            || stored.result_mode != fields.result_mode
            || disposition_tag(stored.disposition) < disposition_tag(fields.disposition)
        {
            return Err(I2bCandidateMeetError::ContributorSatisfactionMismatch);
        }
    }
    Ok(())
}

// Deliberately independent of combine_subject_fields.
fn validate_subject_exactness(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    let first = contributors
        .first()
        .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    let mut duplicable = true;
    let mut discardable = true;
    let mut any_once = false;
    let mut any_call_bound = false;
    let mut maximum = PreUlRequirementDispositionV1::PreUlWellFormed;
    for contributor in contributors {
        budget.count("validation work", 1)?;
        duplicable &= contributor.capability.guarantees_duplicable;
        discardable &= contributor.capability.guarantees_discardable;
        any_once |= contributor.invocation == InvocationMultiplicity::AtMostOnce;
        any_call_bound |= contributor.escape == CallableEscapePolicy::CallBound;
        maximum = disposition_max(maximum, contributor.disposition);
        if contributor.environment != first.environment
            || contributor.capture_lifetime != first.capture_lifetime
            || contributor.parameter_profile != first.parameter_profile
            || contributor.result_mode != first.result_mode
        {
            return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
        }
    }
    if stored.capability.guarantees_duplicable != duplicable
        || stored.capability.guarantees_discardable != discardable
        || stored.invocation
            != if any_once {
                InvocationMultiplicity::AtMostOnce
            } else {
                InvocationMultiplicity::Multiple
            }
        || stored.environment != first.environment
        || stored.capture_lifetime != first.capture_lifetime
        || stored.escape
            != if any_call_bound {
                CallableEscapePolicy::CallBound
            } else {
                CallableEscapePolicy::MayEscape
            }
        || stored.parameter_profile != first.parameter_profile
        || stored.result_mode != first.result_mode
        || stored.disposition != maximum
    {
        return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
    }
    Ok(())
}

// Deliberately independent of combine_candidate_fields.
fn validate_candidate_exactness(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    let first = &contributors
        .first()
        .ok_or(I2bCandidateMeetError::EmptyClosedCandidateSet)?
        .fields;
    let mut duplicable = true;
    let mut discardable = true;
    let mut any_once = false;
    let mut any_call_bound = false;
    let mut maximum = PreUlRequirementDispositionV1::PreUlWellFormed;
    for contributor in contributors {
        budget.count("validation work", 1)?;
        let fields = &contributor.fields;
        duplicable &= fields.capability.guarantees_duplicable;
        discardable &= fields.capability.guarantees_discardable;
        any_once |= fields.invocation == InvocationMultiplicity::AtMostOnce;
        any_call_bound |= fields.escape == CallableEscapePolicy::CallBound;
        maximum = disposition_max(maximum, fields.disposition);
        if fields.environment != first.environment
            || fields.capture_lifetime != first.capture_lifetime
            || fields.parameter_profile != first.parameter_profile
            || fields.result_mode != first.result_mode
        {
            return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
        }
    }
    if stored.capability.guarantees_duplicable != duplicable
        || stored.capability.guarantees_discardable != discardable
        || stored.invocation
            != if any_once {
                InvocationMultiplicity::AtMostOnce
            } else {
                InvocationMultiplicity::Multiple
            }
        || stored.environment != first.environment
        || stored.capture_lifetime != first.capture_lifetime
        || stored.escape
            != if any_call_bound {
                CallableEscapePolicy::CallBound
            } else {
                CallableEscapePolicy::MayEscape
            }
        || stored.parameter_profile != first.parameter_profile
        || stored.result_mode != first.result_mode
        || stored.disposition != maximum
    {
        return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
    }
    Ok(())
}

fn candidate_outcome(
    arm: &CandidateOriginArmV1,
    invocation: &[u8],
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic: &CallableSemanticProtocolIdentity,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CandidateArmOutcomeV1, I2bCandidateMeetError> {
    budget.count("candidate meets", 1)?;
    let contributors = contributors_for_arm(invocation, arm, subjects)?;
    budget.count("memberships", contributors.len())?;
    if contributors
        .iter()
        .any(|value| value.semantic_protocol.canonical_bytes() != semantic.canonical_bytes())
    {
        return Err(I2bCandidateMeetError::ForeignSemanticProtocol);
    }
    let subject = candidate_subject(arm, &contributors, session, budget)?;
    let contributor_ids = contributors
        .iter()
        .map(|value| value.identity.clone())
        .collect::<Vec<_>>();
    let origin_declarations = contributors
        .iter()
        .map(|value| value.protocol_declaration.clone())
        .collect::<Vec<_>>();
    let producer = requirement_producer(
        ClosedCandidateMeetStageV1::CandidateDefinitionSubjectMeet,
        contributor_ids
            .iter()
            .map(|value| value.canonical_bytes().to_vec().into_boxed_slice()),
        session,
        budget,
    )?;
    let outcome = match combine_subject_fields(&contributors) {
        Ok(fields) => {
            validate_subject_satisfaction(&fields, &contributors, budget)?;
            validate_subject_exactness(&fields, &contributors, budget)?;
            let mut payload = vec![1];
            write_bytes(&mut payload, subject.identity.canonical_bytes())?;
            write_bytes(&mut payload, use_declaration.canonical_bytes())?;
            write_bytes(&mut payload, semantic.canonical_bytes())?;
            write_bytes(&mut payload, producer.canonical_bytes())?;
            write_len(&mut payload, contributor_ids.len())?;
            for contributor in &contributor_ids {
                write_bytes(&mut payload, contributor.canonical_bytes())?;
            }
            write_len(&mut payload, origin_declarations.len())?;
            for declaration in &origin_declarations {
                write_bytes(&mut payload, declaration.canonical_bytes())?;
            }
            encode_fields(&mut payload, &fields)?;
            budget.canonical_bytes(
                StableCandidateDefinitionRequirementIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableCandidateDefinitionRequirementIdentityV1::mint(session, payload)?;
            let canonical_bytes = identity.canonical_bytes().to_vec().into_boxed_slice();
            CandidateDefinitionMeetOutcomeV1::Requirement(CandidateCallableUsageRequirementV1 {
                subject,
                use_declaration: use_declaration.clone(),
                semantic_protocol: semantic.clone(),
                producer,
                fields,
                contributors: contributor_ids.into_boxed_slice(),
                candidate_origin_declarations: origin_declarations.into_boxed_slice(),
                canonical_bytes,
                identity,
            })
        }
        Err(mismatch_fields) => {
            let mismatch_facts =
                candidate_mismatch_facts(&mismatch_fields, &contributors, session, budget)?;
            let mut payload = vec![2];
            write_bytes(&mut payload, subject.identity.canonical_bytes())?;
            write_bytes(&mut payload, use_declaration.canonical_bytes())?;
            write_bytes(&mut payload, semantic.canonical_bytes())?;
            write_bytes(&mut payload, producer.canonical_bytes())?;
            write_len(&mut payload, contributor_ids.len())?;
            for contributor in &contributor_ids {
                write_bytes(&mut payload, contributor.canonical_bytes())?;
            }
            write_len(&mut payload, origin_declarations.len())?;
            for declaration in &origin_declarations {
                write_bytes(&mut payload, declaration.canonical_bytes())?;
            }
            write_len(&mut payload, mismatch_facts.len())?;
            for fact in mismatch_facts.iter() {
                write_bytes(&mut payload, fact.identity.canonical_bytes())?;
            }
            budget.canonical_bytes(
                StableCandidateNoCommonProtocolIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableCandidateNoCommonProtocolIdentityV1::mint(session, payload)?;
            let canonical_bytes = identity.canonical_bytes().to_vec().into_boxed_slice();
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(
                CanonicalCandidateNoCommonProtocolV1 {
                    subject,
                    use_declaration: use_declaration.clone(),
                    semantic_protocol: semantic.clone(),
                    producer,
                    contributors: contributor_ids.into_boxed_slice(),
                    candidate_origin_declarations: origin_declarations.into_boxed_slice(),
                    mismatch_facts,
                    canonical_bytes,
                    identity,
                },
            )
        }
    };
    Ok(CandidateArmOutcomeV1 {
        ordinal: arm.ordinal,
        arm: arm.identity.clone(),
        candidate: arm.candidate.clone(),
        outcome,
    })
}

fn lifted_candidate_mismatch_facts(
    outcomes: &[CandidateArmOutcomeV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    let mut grouped = BTreeMap::<MeetMismatchFieldV1, Vec<MeetMismatchObservationV1>>::new();
    for arm in outcomes {
        if let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) = &arm.outcome {
            for fact in no_common.mismatch_facts.iter() {
                for observation in fact.observations.iter() {
                    grouped
                        .entry(fact.field)
                        .or_default()
                        .push(MeetMismatchObservationV1 {
                            participant: observation.participant.clone(),
                            observed_value: observation.observed_value.clone(),
                            lifted_candidate: Some((
                                arm.ordinal,
                                arm.arm.clone(),
                                arm.outcome.canonical_bytes().to_vec().into_boxed_slice(),
                            )),
                        });
                }
            }
        }
    }
    let mut facts = Vec::new();
    for (field, observations) in grouped {
        facts.push(mint_mismatch_fact(
            MeetMismatchStageV1::CandidateDefinitionMeet,
            field,
            observations,
            session,
            budget,
        )?);
    }
    facts.sort_by(|left, right| left.field.cmp(&right.field));
    Ok(facts.into_boxed_slice())
}

fn closed_protocol_outcome(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    budget.count("protocol meets", 1)?;
    if candidate_outcomes.is_empty() {
        return Err(I2bCandidateMeetError::EmptyClosedCandidateSet);
    }
    let any_no_common = candidate_outcomes.iter().any(|outcome| {
        matches!(
            outcome.outcome,
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_)
        )
    });
    if any_no_common {
        let facts = lifted_candidate_mismatch_facts(&candidate_outcomes, session, budget)?;
        return closed_no_common(
            site,
            declaration,
            semantic,
            candidate_outcomes,
            facts,
            session,
            budget,
        );
    }
    let requirements = candidate_outcomes
        .iter()
        .map(|outcome| match &outcome.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) => Ok(value),
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                Err(I2bCandidateMeetError::MalformedClosedAuthority)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let contributor_ids = requirements
        .iter()
        .map(|value| value.identity.clone())
        .collect::<Vec<_>>();
    let producer = requirement_producer(
        ClosedCandidateMeetStageV1::ProtocolCandidateMeet,
        contributor_ids
            .iter()
            .map(|value| value.canonical_bytes().to_vec().into_boxed_slice()),
        session,
        budget,
    )?;
    match combine_candidate_fields(&requirements) {
        Ok(fields) => {
            validate_candidate_satisfaction(&fields, &requirements, budget)?;
            validate_candidate_exactness(&fields, &requirements, budget)?;
            let mut payload = vec![1];
            write_bytes(&mut payload, site.identity.canonical_bytes())?;
            write_bytes(&mut payload, declaration.declaration.canonical_bytes())?;
            write_bytes(&mut payload, semantic.canonical_bytes())?;
            write_bytes(&mut payload, producer.canonical_bytes())?;
            write_len(&mut payload, contributor_ids.len())?;
            for contributor in &contributor_ids {
                write_bytes(&mut payload, contributor.canonical_bytes())?;
            }
            encode_fields(&mut payload, &fields)?;
            budget.canonical_bytes(
                StableProtocolUsageRequirementIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableProtocolUsageRequirementIdentityV1::mint(session, payload)?;
            let canonical_bytes = identity.canonical_bytes().to_vec().into_boxed_slice();
            Ok(ClosedProtocolUseMeetOutcomeV1::Requirement(
                CallableProtocolUsageRequirementV1 {
                    use_site: site.identity.clone(),
                    use_declaration: declaration.declaration.clone(),
                    semantic_protocol: semantic.clone(),
                    producer,
                    fields,
                    candidate_requirements: contributor_ids.into_boxed_slice(),
                    canonical_bytes,
                    identity,
                },
            ))
        }
        Err(mismatch_fields) => {
            let facts = protocol_mismatch_facts(&mismatch_fields, &requirements, session, budget)?;
            closed_no_common(
                site,
                declaration,
                semantic,
                candidate_outcomes,
                facts,
                session,
                budget,
            )
        }
    }
}

fn closed_no_common(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    let mut payload = vec![2];
    write_bytes(&mut payload, site.identity.canonical_bytes())?;
    write_bytes(&mut payload, declaration.declaration.canonical_bytes())?;
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    write_len(&mut payload, candidate_outcomes.len())?;
    for outcome in &candidate_outcomes {
        payload.extend_from_slice(&outcome.ordinal.to_le_bytes());
        write_bytes(&mut payload, outcome.arm.canonical_bytes())?;
        write_bytes(&mut payload, outcome.outcome.canonical_bytes())?;
    }
    write_len(&mut payload, mismatch_facts.len())?;
    for fact in mismatch_facts.iter() {
        write_bytes(&mut payload, fact.identity.canonical_bytes())?;
    }
    budget
        .canonical_bytes(StableClosedUseNoCommonProtocolIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableClosedUseNoCommonProtocolIdentityV1::mint(session, payload)?;
    let canonical_bytes = identity.canonical_bytes().to_vec().into_boxed_slice();
    Ok(ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(
        CanonicalClosedUseNoCommonProtocolV1 {
            use_site: site.identity.clone(),
            use_declaration: declaration.declaration.clone(),
            semantic_protocol: semantic.clone(),
            candidate_outcomes: candidate_outcomes.into_boxed_slice(),
            mismatch_facts,
            canonical_bytes,
            identity,
        },
    ))
}

fn validate_dense_arms(arms: &[CandidateOriginArmV1]) -> Result<(), I2bCandidateMeetError> {
    if arms.is_empty() {
        return Err(I2bCandidateMeetError::EmptyClosedCandidateSet);
    }
    let mut seen_candidates = BTreeSet::new();
    for (ordinal, arm) in arms.iter().enumerate() {
        if usize::try_from(arm.ordinal).ok() != Some(ordinal) {
            return Err(I2bCandidateMeetError::InvalidDenseCandidateOrdinals);
        }
        if !seen_candidates.insert(arm.candidate.canonical_bytes().to_vec()) {
            return Err(I2bCandidateMeetError::DuplicateCandidate);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn closed_use(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    candidates: &OriginAwareCandidateKnowledgeV1,
    invocation: Box<[u8]>,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Err(I2bCandidateMeetError::MalformedClosedAuthority);
    };
    validate_dense_arms(arms)?;
    let declaration = generated_declaration(&site, session, budget)?;
    let relation = closed_relation(
        local,
        &site,
        &declaration,
        semantic,
        shadow,
        session,
        budget,
    )?;
    let mut outcomes = Vec::with_capacity(arms.len());
    for arm in arms.iter() {
        outcomes.push(candidate_outcome(
            arm,
            &invocation,
            &declaration.declaration,
            semantic,
            subjects,
            session,
            budget,
        )?);
    }
    let outcome = closed_protocol_outcome(
        &site,
        &declaration,
        semantic,
        outcomes.clone(),
        session,
        budget,
    )?;
    let mut bytes = vec![1];
    write_bytes(&mut bytes, site.identity.canonical_bytes())?;
    write_bytes(&mut bytes, declaration.declaration.canonical_bytes())?;
    write_bytes(&mut bytes, relation.identity().canonical_bytes())?;
    write_len(&mut bytes, outcomes.len())?;
    for candidate in &outcomes {
        write_bytes(&mut bytes, candidate.outcome.canonical_bytes())?;
    }
    write_bytes(&mut bytes, outcome.canonical_bytes())?;
    Ok((
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates: outcomes.into_boxed_slice(),
            outcome,
        },
        bytes.into_boxed_slice(),
    ))
}

fn open_use(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    let relation = open_relation(local, &site, semantic, shadow, session, budget)?;
    let mut payload = vec![2];
    write_bytes(&mut payload, site.identity.canonical_bytes())?;
    write_bytes(&mut payload, relation.identity().canonical_bytes())?;
    write_bytes(&mut payload, semantic.canonical_bytes())?;
    budget.canonical_bytes(StableOpenProtocolUseOutcomeIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableOpenProtocolUseOutcomeIdentityV1::mint(session, payload)?;
    let outcome = OpenProtocolUseOutcomeV1 {
        use_site: site.identity.clone(),
        relation: relation.identity().clone(),
        semantic_protocol: semantic.clone(),
        identity,
    };
    let mut bytes = vec![2];
    write_bytes(&mut bytes, site.identity.canonical_bytes())?;
    write_bytes(&mut bytes, relation.identity().canonical_bytes())?;
    write_bytes(&mut bytes, outcome.identity.canonical_bytes())?;
    Ok((
        ProspectiveUseOutcomeV1::Open { relation, outcome },
        bytes.into_boxed_slice(),
    ))
}

fn derive_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    limits: I2bCandidateMeetLimits,
    order: TraversalOrder,
    consult_v4: bool,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bCandidateMeetBudget::new(limits);
    let mut ordinary_uses = Vec::new();
    let mut ordinary_invocations = ordinary.invocations.iter().collect::<Vec<_>>();
    let mut traversal_invocations = traversal.invocations.iter().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        ordinary_invocations.reverse();
        traversal_invocations.reverse();
    }
    for invocation in ordinary_invocations {
        budget.count("prospective uses", 1)?;
        let site = use_site(
            invocation.owner_definition,
            &invocation.structural_occurrence,
            ProtocolUseKindV1::OrdinaryIndirectCall,
            &[],
            shadow,
            &mut session,
            &mut budget,
        )?;
        let (outcome, payload) = match &invocation.candidates {
            OriginAwareCandidateKnowledgeV1::Closed { .. } => {
                if invocation.protocol_use_declaration
                    != OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
                {
                    return Err(I2bCandidateMeetError::InvalidOrdinaryDeclarationDisposition);
                }
                closed_use(
                    site.clone(),
                    invocation.local_protocol,
                    &invocation.semantic_protocol,
                    &invocation.candidates,
                    encoded_invocation(2, invocation.identity.canonical_bytes())?,
                    shadow,
                    subjects,
                    &mut session,
                    &mut budget,
                )?
            }
            OriginAwareCandidateKnowledgeV1::Open => {
                if invocation.protocol_use_declaration
                    != OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
                {
                    return Err(I2bCandidateMeetError::InvalidOrdinaryDeclarationDisposition);
                }
                open_use(
                    site.clone(),
                    invocation.local_protocol,
                    &invocation.semantic_protocol,
                    shadow,
                    &mut session,
                    &mut budget,
                )?
            }
        };
        budget.canonical_bytes(
            StableProspectiveOrdinaryProtocolUseIdentityV1::DOMAIN.len() + payload.len(),
        )?;
        let identity =
            StableProspectiveOrdinaryProtocolUseIdentityV1::mint(&mut session, payload.into_vec())?;
        ordinary_uses.push(ProspectiveOrdinaryProtocolUseV1 {
            site,
            outcome,
            identity,
        });
    }
    let mut traversal_uses = Vec::new();
    for invocation in traversal_invocations {
        budget.count("prospective uses", 1)?;
        let kind = ProtocolUseKindV1::traversal(invocation.primitive)?;
        let site = use_site(
            invocation.owner_definition,
            &invocation.structural_occurrence,
            kind,
            &invocation.callback_component_path,
            shadow,
            &mut session,
            &mut budget,
        )?;
        let (outcome, mut payload) = match &invocation.candidates {
            OriginAwareCandidateKnowledgeV1::Closed { .. } => closed_use(
                site.clone(),
                invocation.local_protocol,
                &invocation.semantic_protocol,
                &invocation.candidates,
                encoded_invocation(1, invocation.identity.canonical_bytes())?,
                shadow,
                subjects,
                &mut session,
                &mut budget,
            )?,
            OriginAwareCandidateKnowledgeV1::Open => open_use(
                site.clone(),
                invocation.local_protocol,
                &invocation.semantic_protocol,
                shadow,
                &mut session,
                &mut budget,
            )?,
        };
        let mut tagged = vec![kind.tag()];
        tagged.extend_from_slice(&payload);
        payload = tagged.into_boxed_slice();
        budget.canonical_bytes(
            StableProspectiveTraversalProtocolUseIdentityV1::DOMAIN.len() + payload.len(),
        )?;
        let identity = StableProspectiveTraversalProtocolUseIdentityV1::mint(
            &mut session,
            payload.into_vec(),
        )?;
        traversal_uses.push(ProspectiveTraversalProtocolUseV1 {
            site,
            primitive: invocation.primitive,
            outcome,
            identity,
        });
    }
    ordinary_uses.sort_by(|left, right| left.identity.cmp(&right.identity));
    traversal_uses.sort_by(|left, right| left.identity.cmp(&right.identity));
    let mut root_payload = Vec::new();
    write_bytes(&mut root_payload, subjects.root.canonical_bytes())?;
    write_len(&mut root_payload, ordinary_uses.len())?;
    for value in &ordinary_uses {
        write_bytes(&mut root_payload, value.identity.canonical_bytes())?;
    }
    write_len(&mut root_payload, traversal_uses.len())?;
    for value in &traversal_uses {
        write_bytes(&mut root_payload, value.identity.canonical_bytes())?;
    }
    budget.canonical_bytes(
        StablePrivateCandidateProtocolMeetIdentityV1::DOMAIN.len() + root_payload.len(),
    )?;
    let root = StablePrivateCandidateProtocolMeetIdentityV1::mint(&mut session, root_payload)?;
    let result = PrivateCandidateProtocolMeetDerivationV1 {
        ordinary: ordinary_uses.into_boxed_slice(),
        traversal: traversal_uses.into_boxed_slice(),
        subject_requirement_root: subjects.root.clone(),
        root,
        readiness: budget.counters,
    };
    // V4 is consulted only after every native I2B-C byte has sealed.
    if consult_v4 {
        i2b_candidate_origin::compare_v4_projection(
            module
                .callable_topology
                .as_ref()
                .ok_or(I2bCandidateMeetError::V4ProjectionMismatch)?,
            shadow,
            &traversal.invocations,
        )
        .map_err(|_| I2bCandidateMeetError::V4ProjectionMismatch)?;
        i2b_candidate_origin::compare_ordinary_v4_projection(
            module
                .callable_topology
                .as_ref()
                .ok_or(I2bCandidateMeetError::V4ProjectionMismatch)?,
            shadow,
            &ordinary.invocations,
        )
        .map_err(|_| I2bCandidateMeetError::V4ProjectionMismatch)?;
    }
    Ok(result)
}

pub(super) fn derive_candidate_protocol_meets(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        true,
    )
}

pub(super) fn independently_reconstruct_candidate_protocol_meets(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<(), I2bCandidateMeetError> {
    let reconstructed = derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Reverse,
        true,
    )?;
    if stored != &reconstructed {
        return Err(I2bCandidateMeetError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    if stored.subject_requirement_root != subjects.root {
        return Err(I2bCandidateMeetError::ReconstructionMismatch);
    }
    let mut validation_budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
    for value in stored.ordinary.iter() {
        value.site.identity.validate()?;
        value.identity.validate()?;
        validate_outcome(&value.outcome, subjects, &mut validation_budget)?;
    }
    for value in stored.traversal.iter() {
        value.site.identity.validate()?;
        value.identity.validate()?;
        validate_outcome(&value.outcome, subjects, &mut validation_budget)?;
    }
    Ok(())
}

fn validate_outcome(
    outcome: &ProspectiveUseOutcomeV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    match outcome {
        ProspectiveUseOutcomeV1::Open { relation, outcome } => {
            relation.identity().validate()?;
            outcome.identity.validate()?;
            if !matches!(
                relation,
                PrivateCallableProtocolUseRelationV1::OpenUnresolved { .. }
            ) {
                return Err(I2bCandidateMeetError::OpenDeclaredAuthorityUnavailable);
            }
        }
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates,
            outcome,
        } => {
            declaration.producer.validate()?;
            declaration.declaration.validate()?;
            relation.identity().validate()?;
            for candidate in candidates.iter() {
                match &candidate.outcome {
                    CandidateDefinitionMeetOutcomeV1::Requirement(requirement) => {
                        requirement.identity.validate()?;
                        if requirement.canonical_bytes.as_ref()
                            != requirement.identity.canonical_bytes()
                            || canonical_identity_bytes(
                                StableCandidateDefinitionRequirementIdentityV1::DOMAIN,
                                &canonical_candidate_requirement_payload(requirement)?,
                            ) != requirement.identity.canonical_bytes()
                        {
                            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                        }
                        let contributors = requirement
                            .contributors
                            .iter()
                            .map(|identity| {
                                subjects
                                    .requirements
                                    .iter()
                                    .find(|stored| {
                                        stored.identity.canonical_bytes()
                                            == identity.canonical_bytes()
                                    })
                                    .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        validate_subject_satisfaction(&requirement.fields, &contributors, budget)?;
                        validate_subject_exactness(&requirement.fields, &contributors, budget)?;
                    }
                    CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) => {
                        no_common.identity.validate()?;
                        if no_common.canonical_bytes.as_ref()
                            != no_common.identity.canonical_bytes()
                        {
                            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                        }
                        for fact in no_common.mismatch_facts.iter() {
                            fact.identity.validate()?;
                        }
                    }
                }
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement) => {
                    requirement.identity.validate()?;
                    if requirement.canonical_bytes.as_ref()
                        != requirement.identity.canonical_bytes()
                        || canonical_identity_bytes(
                            StableProtocolUsageRequirementIdentityV1::DOMAIN,
                            &canonical_protocol_requirement_payload(requirement)?,
                        ) != requirement.identity.canonical_bytes()
                    {
                        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                    }
                    let contributors = candidates
                        .iter()
                        .map(|candidate| match &candidate.outcome {
                            CandidateDefinitionMeetOutcomeV1::Requirement(value) => Ok(value),
                            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                                Err(I2bCandidateMeetError::MalformedClosedAuthority)
                            }
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    validate_candidate_satisfaction(&requirement.fields, &contributors, budget)?;
                    validate_candidate_exactness(&requirement.fields, &contributors, budget)?;
                }
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    no_common.identity.validate()?;
                    if no_common.canonical_bytes.as_ref() != no_common.identity.canonical_bytes() {
                        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                    }
                    for fact in no_common.mismatch_facts.iter() {
                        fact.identity.validate()?;
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn derive_with_limits_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    readiness: I2bCandidateMeetReadiness,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits {
            use_sites: readiness.use_sites,
            declarations: readiness.declarations,
            relations: readiness.relations,
            candidate_meets: readiness.candidate_meets,
            memberships: readiness.memberships,
            mismatch_facts: readiness.mismatch_facts,
            mismatch_observations: readiness.mismatch_observations,
            protocol_meets: readiness.protocol_meets,
            prospective_uses: readiness.prospective_uses,
            validation_work: readiness.validation_work,
            reconstruction_work: readiness.reconstruction_work,
            canonical_bytes: readiness.canonical_bytes,
            aggregate: readiness.aggregate,
        },
        TraversalOrder::Forward,
        true,
    )
}

#[cfg(test)]
fn derive_native_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        false,
    )
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I2bCandidateMeetCensus {
    ordinary: usize,
    traversal: usize,
    closed: usize,
    open: usize,
    declarations: usize,
    candidate_requirements: usize,
    candidate_no_common: usize,
    protocol_requirements: usize,
    protocol_no_common: usize,
}

#[cfg(test)]
fn census(value: &PrivateCandidateProtocolMeetDerivationV1) -> I2bCandidateMeetCensus {
    fn add(outcome: &ProspectiveUseOutcomeV1, census: &mut I2bCandidateMeetCensus) {
        match outcome {
            ProspectiveUseOutcomeV1::Open { .. } => census.open += 1,
            ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } => {
                census.closed += 1;
                census.declarations += 1;
                for candidate in candidates.iter() {
                    match candidate.outcome {
                        CandidateDefinitionMeetOutcomeV1::Requirement(_) => {
                            census.candidate_requirements += 1;
                        }
                        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                            census.candidate_no_common += 1;
                        }
                    }
                }
                match outcome {
                    ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {
                        census.protocol_requirements += 1;
                    }
                    ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(_) => {
                        census.protocol_no_common += 1;
                    }
                }
            }
        }
    }
    let mut result = I2bCandidateMeetCensus {
        ordinary: value.ordinary.len(),
        traversal: value.traversal.len(),
        ..I2bCandidateMeetCensus::default()
    };
    for value in value.ordinary.iter() {
        add(&value.outcome, &mut result);
    }
    for value in value.traversal.iter() {
        add(&value.outcome, &mut result);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(seed: u8) -> SemanticParameterUsageProfileV1 {
        let mut session = I1Session::new(I1Limits::default());
        SemanticParameterUsageProfileV1 {
            application_convention: StableSourceApplicationConventionIdentity::mint(
                &mut session,
                vec![seed, 1],
            )
            .unwrap(),
            logical_parameters: Box::new([]),
            identity: StableSemanticParameterUsageProfileIdentityV1::mint(
                &mut session,
                vec![seed, 2],
            )
            .unwrap(),
        }
    }

    fn fields() -> MeetFieldsV1 {
        let mut session = I1Session::new(I1Limits::default());
        MeetFieldsV1 {
            invocation: InvocationMultiplicity::Multiple,
            environment: EnvironmentConsumption::Borrowed,
            capability: ProtocolCapabilityGuaranteeV1 {
                guarantees_duplicable: true,
                guarantees_discardable: true,
            },
            capture_lifetime: CaptureLifetimeClass::Static,
            escape: CallableEscapePolicy::MayEscape,
            parameter_profile: profile(7),
            result_mode: SemanticResultUsageMode::Trivial,
            result_identity: StableSemanticResultUsageModeIdentityV1::mint(
                &mut session,
                vec![7, 3],
            )
            .unwrap(),
            disposition: PreUlRequirementDispositionV1::PreUlWellFormed,
        }
    }

    #[test]
    fn i2b_c_exactness_rejects_all_four_legal_but_noncanonical_underclaims() {
        let exact = fields();
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        let mut identity_session = I1Session::new(I1Limits::default());
        let subject = CandidateDefinitionSubjectV1 {
            candidate_owner: StableCallableOwnerDefinitionIdentityV5::mint(
                &mut identity_session,
                vec![0],
            )
            .unwrap(),
            flow_occurrence: StableCallableFlowOccurrenceIdentityV1::mint(
                &mut identity_session,
                vec![1],
            )
            .unwrap(),
            candidate_arm: StableCallableCandidateOriginSetIdentityV1::mint(
                &mut identity_session,
                vec![2],
            )
            .unwrap(),
            contributors: Box::new([]),
            identity: StableCandidateDefinitionSubjectIdentityV1::mint(
                &mut identity_session,
                vec![3],
            )
            .unwrap(),
        };
        let contributor = CandidateCallableUsageRequirementV1 {
            subject,
            use_declaration: StableCallableProtocolDeclarationIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![4],
            )
            .unwrap(),
            semantic_protocol: CallableSemanticProtocolIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![5],
            )
            .unwrap(),
            producer: StableCallableRequirementProducerIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![6],
            )
            .unwrap(),
            fields: exact.clone(),
            contributors: Box::new([]),
            candidate_origin_declarations: Box::new([]),
            canonical_bytes: Box::new([]),
            identity: StableCandidateDefinitionRequirementIdentityV1::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![7],
            )
            .unwrap(),
        };
        let contributors = [&contributor];

        let mut underclaim = exact.clone();
        underclaim.capability.guarantees_duplicable = false;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.invocation = InvocationMultiplicity::AtMostOnce;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.escape = CallableEscapePolicy::CallBound;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact;
        underclaim.disposition = PreUlRequirementDispositionV1::PostUlConformanceRequired;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }

    #[test]
    fn i2b_c_candidate_exactness_rejects_all_four_legal_underclaims() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (_, _, _, subjects) = super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let mut contributor = subjects.requirements[0].clone();
        contributor.capability.guarantees_duplicable = true;
        contributor.capability.guarantees_discardable = true;
        contributor.invocation = InvocationMultiplicity::Multiple;
        contributor.escape = CallableEscapePolicy::MayEscape;
        contributor.disposition = PreUlRequirementDispositionV1::PreUlWellFormed;
        let exact = MeetFieldsV1 {
            invocation: contributor.invocation,
            environment: contributor.environment,
            capability: contributor.capability,
            capture_lifetime: contributor.capture_lifetime,
            escape: contributor.escape,
            parameter_profile: contributor.parameter_profile.clone(),
            result_mode: contributor.result_mode.clone(),
            result_identity: contributor.result_identity.clone(),
            disposition: contributor.disposition,
        };
        let contributors = [&contributor];
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());

        let mut underclaim = exact.clone();
        underclaim.capability.guarantees_duplicable = false;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.invocation = InvocationMultiplicity::AtMostOnce;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.escape = CallableEscapePolicy::CallBound;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact;
        underclaim.disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }

    #[test]
    fn i2b_c_declaration_and_requirement_producer_domains_are_distinct() {
        assert_ne!(
            StableCallableProtocolDeclarationProducerIdentityV1::DOMAIN,
            StableCallableRequirementProducerIdentity::DOMAIN
        );
        assert_ne!(
            StableCallableProtocolDeclarationIdentity::DOMAIN,
            StableCandidateDefinitionRequirementIdentityV1::DOMAIN
        );
    }

    #[test]
    fn i2b_c_digest_collisions_compare_complete_canonical_bytes() {
        let mut session = I1Session::new(I1Limits::default());
        session.force_digest = Some(StableDigestV1([17, 19, 23, 29]));
        StableCallableProtocolUseSiteIdentityV1::mint(&mut session, vec![1, 2, 3]).unwrap();
        assert_eq!(
            StableCallableProtocolUseSiteIdentityV1::mint(&mut session, vec![1, 2, 4]),
            Err(I1Error::StableDigestCollision)
        );
    }

    #[test]
    fn i2b_c_private_firewall_has_no_pipeline_effectaudit_or_usage_consumer() {
        let production = include_str!("../../callable_materialization.rs");
        let pipeline = include_str!("../../pipeline.rs");
        let effect_audit = include_str!("../../effect_audit.rs");
        for source in [production, pipeline, effect_audit] {
            assert!(!source.contains("PrivateCandidateProtocolMeetDerivationV1"));
            assert!(!source.contains("derive_candidate_protocol_meets"));
            assert!(!source.contains("StablePrivateCandidateProtocolMeetIdentityV1"));
        }
        assert!(!include_str!("../../pipeline.rs").contains("CallableTopologyV5"));
    }

    #[test]
    fn i2b_c_closed_traversal_meets_retain_occurrence_local_contributors() {
        let (module, owner) = super::super::tests::occurrence_origin_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        assert_eq!(
            census(&derived),
            I2bCandidateMeetCensus {
                traversal: 3,
                closed: 3,
                declarations: 3,
                candidate_requirements: 3,
                protocol_requirements: 3,
                ..I2bCandidateMeetCensus::default()
            }
        );
        let declarations = derived
            .traversal
            .iter()
            .map(|value| match &value.outcome {
                ProspectiveUseOutcomeV1::Closed { declaration, .. } => {
                    declaration.declaration.canonical_bytes().to_vec()
                }
                ProspectiveUseOutcomeV1::Open { .. } => unreachable!(),
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(declarations.len(), 3);
        let two_origin_candidate = derived
            .traversal
            .iter()
            .find_map(|value| match &value.outcome {
                ProspectiveUseOutcomeV1::Closed { candidates, .. } => {
                    candidates
                        .iter()
                        .find(|candidate| match &candidate.outcome {
                            CandidateDefinitionMeetOutcomeV1::Requirement(requirement) => {
                                requirement.contributors.len() == 2
                            }
                            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => false,
                        })
                }
                ProspectiveUseOutcomeV1::Open { .. } => None,
            })
            .expect("joined traversal candidate with two exact origins");
        let CandidateDefinitionMeetOutcomeV1::Requirement(requirement) =
            &two_origin_candidate.outcome
        else {
            unreachable!()
        };
        assert_eq!(requirement.contributors.len(), 2);
        assert_eq!(requirement.candidate_origin_declarations.len(), 2);
    }

    #[test]
    fn i2b_c_closed_ordinary_use_separates_use_and_origin_declarations() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        assert_eq!(
            census(&derived),
            I2bCandidateMeetCensus {
                ordinary: 1,
                closed: 1,
                declarations: 1,
                candidate_requirements: 1,
                protocol_requirements: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
        let [use_record] = derived.ordinary.as_ref() else {
            unreachable!()
        };
        let ProspectiveUseOutcomeV1::Closed {
            declaration,
            candidates,
            outcome,
            ..
        } = &use_record.outcome
        else {
            unreachable!()
        };
        let [candidate] = candidates.as_ref() else {
            unreachable!()
        };
        let CandidateDefinitionMeetOutcomeV1::Requirement(candidate_requirement) =
            &candidate.outcome
        else {
            unreachable!()
        };
        assert_eq!(candidate_requirement.contributors.len(), 2);
        assert_eq!(candidate_requirement.candidate_origin_declarations.len(), 2);
        assert!(candidate_requirement
            .candidate_origin_declarations
            .iter()
            .all(|origin| origin.canonical_bytes()
                != declaration.declaration.canonical_bytes()));
        assert_eq!(
            candidate_requirement.use_declaration.canonical_bytes(),
            declaration.declaration.canonical_bytes()
        );
        let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol_requirement) = outcome else {
            unreachable!()
        };
        assert_eq!(
            protocol_requirement.use_declaration.canonical_bytes(),
            declaration.declaration.canonical_bytes()
        );
        assert_ne!(
            candidate_requirement.producer.canonical_bytes(),
            protocol_requirement.producer.canonical_bytes()
        );
    }

    #[test]
    fn i2b_c_open_ordinary_and_traversal_uses_are_declaration_free() {
        let (ordinary_module, ordinary_owner) =
            super::super::tests::open_ordinary_indirect_origin_fixture();
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&ordinary_module, &[(ordinary_owner, 1)]);
        let ordinary_result = derive_candidate_protocol_meets(
            &ordinary_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();
        assert_eq!(
            census(&ordinary_result),
            I2bCandidateMeetCensus {
                ordinary: 1,
                open: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
        assert!(matches!(
            ordinary_result.ordinary[0].outcome,
            ProspectiveUseOutcomeV1::Open {
                relation: PrivateCallableProtocolUseRelationV1::OpenUnresolved { .. },
                ..
            }
        ));

        let (traversal_module, traversal_owner) = super::super::tests::open_origin_fixture();
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&traversal_module, &[(traversal_owner, 1)]);
        let traversal_result = derive_candidate_protocol_meets(
            &traversal_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();
        assert_eq!(
            census(&traversal_result),
            I2bCandidateMeetCensus {
                traversal: 1,
                open: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
    }

    #[test]
    fn i2b_c_local_protocol_renumbering_preserves_every_stable_root_byte() {
        let (module, owner, _, local) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let first =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        let (renumbered, renumbered_owner, _, renumbered_local) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(5);
        assert_ne!(local, renumbered_local);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&renumbered, &[(renumbered_owner, 1)]);
        let second =
            derive_candidate_protocol_meets(&renumbered, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        assert_eq!(first.root.canonical_bytes(), second.root.canonical_bytes());
        assert_eq!(
            first.ordinary[0].site.identity.canonical_bytes(),
            second.ordinary[0].site.identity.canonical_bytes()
        );
        let declaration = |value: &PrivateCandidateProtocolMeetDerivationV1| {
            let ProspectiveUseOutcomeV1::Closed { declaration, .. } = &value.ordinary[0].outcome
            else {
                unreachable!()
            };
            declaration.declaration.canonical_bytes().to_vec()
        };
        assert_eq!(declaration(&first), declaration(&second));
    }

    #[test]
    fn i2b_c_native_authority_seals_before_terminal_v4_adapter() {
        let (mut module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let before =
            derive_native_for_test(&module, &shadow, &traversal, &ordinary, &subjects).unwrap();
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .set_first_indirect_candidates_for_test(Box::new([]))
        );
        let after =
            derive_native_for_test(&module, &shadow, &traversal, &ordinary, &subjects).unwrap();
        assert_eq!(before.root.canonical_bytes(), after.root.canonical_bytes());
        assert_eq!(
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects,),
            Err(I2bCandidateMeetError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_c_resource_limits_accept_exact_and_reject_one_under() {
        let (module, owner) = super::super::tests::occurrence_origin_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let exact =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        derive_with_limits_for_test(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            exact.readiness,
        )
        .unwrap();
        let mut limited = exact.readiness;
        limited.use_sites -= 1;
        assert!(matches!(
            derive_with_limits_for_test(
                &module, &shadow, &traversal, &ordinary, &subjects, limited,
            ),
            Err(I2bCandidateMeetError::ResourceLimitExceeded {
                resource: "use sites",
                ..
            })
        ));
        let mut limited = exact.readiness;
        limited.aggregate -= 1;
        assert!(matches!(
            derive_with_limits_for_test(
                &module, &shadow, &traversal, &ordinary, &subjects, limited,
            ),
            Err(I2bCandidateMeetError::ResourceLimitExceeded { .. })
        ));
    }

    #[test]
    fn i2b_c_construct_reconstruct_and_drop_are_safe_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, owner) = super::super::tests::occurrence_origin_fixture(0);
                let (shadow, traversal, ordinary, subjects) =
                    super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
                let derived = derive_candidate_protocol_meets(
                    &module, &shadow, &traversal, &ordinary, &subjects,
                )
                .unwrap();
                independently_reconstruct_candidate_protocol_meets(
                    &module, &shadow, &traversal, &ordinary, &subjects, &derived,
                )
                .unwrap();
                drop(derived);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_c_records_all_simultaneous_equality_mismatches_in_fixed_order() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (_, _, _, subjects) = super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let left = subjects.requirements[0].clone();
        let mut right = left.clone();
        right.environment = match left.environment {
            EnvironmentConsumption::Borrowed => EnvironmentConsumption::Consumed,
            EnvironmentConsumption::Consumed => EnvironmentConsumption::Borrowed,
        };
        right.capture_lifetime = match left.capture_lifetime {
            CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
            _ => CaptureLifetimeClass::Static,
        };
        right.parameter_profile = profile(99);
        right.result_mode = SemanticResultUsageMode::Produced;
        let mismatch = combine_subject_fields(&[&left, &right]).unwrap_err();
        assert_eq!(
            mismatch,
            vec![
                MeetMismatchFieldV1::EnvironmentConsumption,
                MeetMismatchFieldV1::CaptureLifetime,
                MeetMismatchFieldV1::LogicalParameterProfile,
                MeetMismatchFieldV1::ResultMode,
            ]
        );
    }

    #[test]
    fn i2b_c_reminted_noncanonical_candidate_and_protocol_meets_reject() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let mut derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        let mut session = I1Session::new(I1Limits::default());
        let original_candidate = match &derived.ordinary[0].outcome {
            ProspectiveUseOutcomeV1::Closed { candidates, .. } => candidates[0].outcome.clone(),
            ProspectiveUseOutcomeV1::Open { .. } => unreachable!(),
        };
        {
            let ProspectiveUseOutcomeV1::Closed { candidates, .. } =
                &mut derived.ordinary[0].outcome
            else {
                unreachable!()
            };
            let CandidateDefinitionMeetOutcomeV1::Requirement(candidate) =
                &mut candidates[0].outcome
            else {
                unreachable!()
            };
            candidate.fields.invocation = InvocationMultiplicity::AtMostOnce;
            let payload = canonical_candidate_requirement_payload(candidate).unwrap();
            candidate.identity =
                StableCandidateDefinitionRequirementIdentityV1::mint(&mut session, payload)
                    .unwrap();
            candidate.canonical_bytes = candidate
                .identity
                .canonical_bytes()
                .to_vec()
                .into_boxed_slice();
        }
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        assert_eq!(
            validate_outcome(&derived.ordinary[0].outcome, &subjects, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );

        let ProspectiveUseOutcomeV1::Closed { candidates, .. } = &mut derived.ordinary[0].outcome
        else {
            unreachable!()
        };
        candidates[0].outcome = original_candidate;

        {
            let ProspectiveUseOutcomeV1::Closed { outcome, .. } = &mut derived.ordinary[0].outcome
            else {
                unreachable!()
            };
            let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol) = outcome else {
                unreachable!()
            };
            protocol.fields.escape = CallableEscapePolicy::CallBound;
            let payload = canonical_protocol_requirement_payload(protocol).unwrap();
            protocol.identity =
                StableProtocolUsageRequirementIdentityV1::mint(&mut session, payload).unwrap();
            protocol.canonical_bytes = protocol
                .identity
                .canonical_bytes()
                .to_vec()
                .into_boxed_slice();
        }
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        assert_eq!(
            validate_outcome(&derived.ordinary[0].outcome, &subjects, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }
}
